use crate::{
    conversation::{repository, service as conversations},
    db::connection::DbPool,
    error::{AppError, Result},
    llm::{
        providers::{ChatMessage, ChatProvider, MessageContent},
        service as models,
    },
};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};

async fn database() -> DbPool {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    sqlx::migrate!("./migrations").run(&pool).await.unwrap();
    pool
}

#[tokio::test]
async fn default_is_unique_and_survives_invalid_changes() {
    let pool = database().await;
    let original = models::get_default(&pool).await.unwrap();
    let next = models::get_all(&pool)
        .await
        .unwrap()
        .into_iter()
        .find(|m| m.id != original.id)
        .unwrap();
    models::set_default(&pool, next.id).await.unwrap();
    models::set_default(&pool, next.id).await.unwrap();
    assert_eq!(
        models::set_default(&pool, -1).await,
        Err(AppError::ModelMissing)
    );
    let defaults: Vec<_> = models::get_all(&pool)
        .await
        .unwrap()
        .into_iter()
        .filter(|m| m.is_default)
        .map(|m| m.id)
        .collect();
    assert_eq!(defaults, vec![next.id]);
}

struct FakeProvider {
    calls: AtomicUsize,
    model: String,
}

#[async_trait::async_trait]
impl ChatProvider for FakeProvider {
    async fn chat(&self, model: &str, messages: &[ChatMessage]) -> Result<String> {
        assert_eq!(model, self.model);
        assert_eq!(messages.last().unwrap().role, "user");
        match self.calls.fetch_add(1, Ordering::SeqCst) {
            0 => Err(AppError::Unavailable),
            1 => {
                assert_eq!(messages.len(), 1);
                Ok("respuesta".into())
            }
            _ => {
                assert_eq!(messages.len(), 3);
                assert_eq!(
                    serde_json::to_value(&messages[1]).unwrap(),
                    json!({"role":"assistant","content":"respuesta"})
                );
                Ok("segunda respuesta".into())
            }
        }
    }
}

#[tokio::test]
async fn retries_preserve_history_and_the_conversation_model() {
    let pool = database().await;
    let original = models::get_default(&pool).await.unwrap();
    let conv = conversations::create(&pool, "Chat".into(), None)
        .await
        .unwrap();
    assert_eq!(conv.llm_model_id, original.id);
    let next = models::get_all(&pool)
        .await
        .unwrap()
        .into_iter()
        .find(|m| m.id != original.id)
        .unwrap();
    models::set_default(&pool, next.id).await.unwrap();
    let new = conversations::create(&pool, "Nuevo".into(), None)
        .await
        .unwrap();
    assert_eq!(new.llm_model_id, next.id);
    let fake = FakeProvider {
        calls: AtomicUsize::new(0),
        model: original.model_name,
    };
    let active = models::ActiveChats::default();
    let resolve = |name: &str| {
        assert_eq!(name, "openai");
        Ok(&fake as &dyn ChatProvider)
    };
    let send = || {
        active.chat(
            &pool,
            conv.id,
            "a",
            MessageContent::Text("hola".into()),
            resolve,
        )
    };
    assert!(matches!(send().await, Err(AppError::Unavailable)));
    assert!(repository::messages(&pool, conv.id)
        .await
        .unwrap()
        .is_empty());
    let turn = send().await.unwrap();
    assert_eq!(send().await.unwrap().assistant.id, turn.assistant.id);
    assert!(matches!(
        active
            .chat(
                &pool,
                conv.id,
                "a",
                MessageContent::Text("otro".into()),
                resolve
            )
            .await,
        Err(AppError::Conflict)
    ));
    assert_eq!(fake.calls.load(Ordering::SeqCst), 2);
    assert_eq!(repository::messages(&pool, conv.id).await.unwrap().len(), 2);
    let blocks = serde_json::from_value(json!([
        {"type":"text","text":"imagen"},
        {"type":"image_url","image_url":{"url":"data:image/png;base64,AA=="}}
    ]))
    .unwrap();
    active
        .chat(&pool, conv.id, "b", blocks, resolve)
        .await
        .unwrap();
    assert_eq!(repository::messages(&pool, conv.id).await.unwrap().len(), 4);
    assert!(repository::messages(&pool, new.id)
        .await
        .unwrap()
        .is_empty());
    conversations::delete_by_id(&pool, conv.id).await.unwrap();
    assert!(repository::messages(&pool, conv.id)
        .await
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn simultaneous_sends_do_not_duplicate_provider_calls() {
    let pool = database().await;
    let chat = models::ActiveChats::default();
    let conv = conversations::create(&pool, "Chat".into(), None)
        .await
        .unwrap();
    let fake = FakeProvider {
        calls: AtomicUsize::new(1),
        model: models::get_default(&pool).await.unwrap().model_name,
    };
    let send = || {
        chat.chat(
            &pool,
            conv.id,
            "a",
            MessageContent::Text("hola".into()),
            |_| Ok(&fake as &dyn ChatProvider),
        )
    };
    let (first, second) = tokio::join!(biased; send(),send());
    assert!(first.is_ok());
    assert!(matches!(second, Err(AppError::Busy)));
    assert!(send().await.is_ok());
    assert_eq!(fake.calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn migration_preserves_preexisting_messages() {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    sqlx::raw_sql(include_str!(
        "../migrations/20260208125429_init_schema.up.sql"
    ))
    .execute(&pool)
    .await
    .unwrap();
    let id = conversations::create(&pool, "Anterior".into(), None)
        .await
        .unwrap()
        .id;
    sqlx::query("INSERT INTO messages(conversation_id,role,content) VALUES (?, 'user', ?)")
        .bind(id)
        .bind("texto anterior")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::raw_sql(include_str!(
        "../migrations/20261229000000_chat_requests.up.sql"
    ))
    .execute(&pool)
    .await
    .unwrap();
    let old = repository::messages(&pool, id).await.unwrap();
    assert_eq!(old[0].content, "texto anterior");
    repository::save_turn(&pool, id, "next", Some(old[0].id), "mensaje", "respuesta")
        .await
        .unwrap();
    assert_eq!(repository::messages(&pool, id).await.unwrap().len(), 3);
}

#[tokio::test]
async fn stale_history_and_failed_second_write_never_leave_half_a_turn() {
    let pool = database().await;
    let id = conversations::create(&pool, "Chat".into(), None)
        .await
        .unwrap()
        .id;
    let initial = repository::save_turn(&pool, id, "a", None, "one", "two")
        .await
        .unwrap();
    assert!(matches!(
        repository::save_turn(&pool, id, "b", None, "three", "four").await,
        Err(AppError::Conflict)
    ));
    sqlx::query(
        "CREATE TRIGGER fail_reply BEFORE INSERT ON messages WHEN NEW.role='assistant'
        BEGIN SELECT RAISE(ABORT, 'failed'); END",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert!(
        repository::save_turn(&pool, id, "c", Some(initial.assistant.id), "three", "four")
            .await
            .is_err()
    );
    assert_eq!(repository::messages(&pool, id).await.unwrap().len(), 2);
}

#[test]
fn ipc_contracts() {
    use tauri::test::{get_ipc_response, mock_builder, mock_context, noop_assets, INVOKE_KEY};
    keyring::set_default_credential_builder(keyring::mock::default_credential_builder());
    let pool = tauri::async_runtime::block_on(database());
    let app = crate::register_commands(mock_builder())
        .manage(pool.clone())
        .build(mock_context(noop_assets()))
        .unwrap();
    let window = tauri::WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let invoke = |cmd: &str, body: Value| {
        get_ipc_response(
            &window,
            tauri::webview::InvokeRequest {
                cmd: cmd.into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                url: "http://tauri.localhost".parse().unwrap(),
                body: body.into(),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.into(),
            },
        )
        .map(|v| v.deserialize::<Value>().unwrap())
    };
    assert!(invoke("get_api_key", json!({})).is_err());
    assert!(invoke("add_message", json!({})).is_err());
    assert_eq!(invoke("has_api_key", json!({})), Ok(json!(false)));
    assert_eq!(
        invoke("set_api_key", json!({"apiKey":" "})),
        Err(json!(AppError::InvalidInput))
    );
    assert_eq!(invoke("delete_api_key", json!({})), Ok(Value::Null));
    let models = invoke("get_available_models", json!({})).unwrap();
    let model = &models[1];
    assert!(model["provider_id"].is_i64());
    assert_eq!(
        invoke("set_default_model", json!({"modelId":model["id"]})),
        Ok(Value::Null)
    );
    assert_eq!(
        invoke("get_default_model", json!({})).unwrap()["id"],
        model["id"]
    );
    let conv = invoke("create_conversation", json!({"title":"Chat"})).unwrap();
    assert_eq!(conv["llm_model_id"], model["id"]);
    assert_eq!(invoke("get_all_conversation", json!({})).unwrap()[0], conv);
    let id = &conv["id"];
    assert_eq!(
        invoke(
            "chat_with_llm",
            json!({"conversationId":id,"requestId":"first","content":"hola"})
        ),
        Err(json!(AppError::NoKey))
    );
    tauri::async_runtime::block_on(repository::save_turn(
        &pool,
        id.as_i64().unwrap(),
        "first",
        None,
        r#""hola""#,
        r#""respuesta""#,
    ))
    .unwrap();
    let replay = invoke(
        "chat_with_llm",
        json!({"conversationId":id,"requestId":"first","content":"hola"}),
    )
    .unwrap();
    assert_eq!(replay["user"]["conversation_id"], *id);
    assert_eq!(replay["user"]["role"], "user");
    assert_eq!(replay["assistant"]["role"], "assistant");
    assert_eq!(replay["assistant"]["content"], r#""respuesta""#);
    assert_eq!(
        invoke("delete_conversation_by_id", json!({"conversationId":id})),
        Ok(id.clone())
    );
}
