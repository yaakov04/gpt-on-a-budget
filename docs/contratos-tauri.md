# Contratos del backend de escritorio

Los servicios TypeScript usan `call` de `src/services/tauri.ts`. El contrato completo está tipado en `src/interfaces/TauriContracts.ts`. Los argumentos usan camelCase y las respuestas mantienen los campos snake_case de Rust. Los IDs se almacenan como `i64`; el cliente debe comprobar que sean enteros positivos seguros con `safeId` antes de usarlos.

| Comando | Argumentos | Resultado | Errores de dominio habituales |
|---|---|---|---|
| `get_all_conversation` | Ninguno | `ConversationDto[]` de más reciente a más antigua; mensajes por ID ascendente | Base de datos |
| `create_conversation` | `title`, `llmModelId` opcional | `ConversationDto` con `messages: []` | Título vacío, modelo inexistente, falta de predeterminado |
| `delete_conversation_by_id` | `conversationId` | ID eliminado; borra sus mensajes en cascada | Conversación inexistente |
| `get_available_models` | Ninguno | `ModelDto[]` | Base de datos |
| `get_default_model` | Ninguno | `ModelDto` | Falta de predeterminado |
| `set_default_model` | `modelId` | `null` | Modelo inexistente; conserva el anterior |
| `chat_with_llm` | `conversationId`, `requestId`, `content` | `{ user: MessageDto, assistant: MessageDto }` | Entrada inválida, conversación ocupada, conflicto, credenciales, proveedor o base de datos |
| `set_api_key` | `apiKey` | `null` | Clave vacía o llavero inaccesible |
| `has_api_key` | Ninguno | `boolean` | Llavero inaccesible; la ausencia de clave devuelve `false` |
| `delete_api_key` | Ninguno | `null`, incluso si ya se eliminó | Llavero inaccesible |

Los errores de dominio rechazan la promesa con un mensaje fijo en español. Las llamadas sin resultado se tipan `void`. No registrar los argumentos de los comandos. La interfaz debe vaciar el campo de clave al guardarla y consultar únicamente `has_api_key`. Se retiraron `get_api_key` y `add_message`.

## Un envío y sus reintentos

```ts
const requestId = crypto.randomUUID();
const turn = await call("chat_with_llm", { conversationId, requestId, content: "Hola" });
```

- Un envío nuevo necesita un `requestId` distinto, de hasta 128 bytes. Para reintentar, conservar el contenido y el identificador originales. El cliente mantiene el borrador hasta recibir el turno confirmado.
- `content` acepta texto o una lista de bloques `{ type: "text", text }` y `{ type: "image_url", image_url: { url } }`. Para imágenes se admiten datos base64 con prefijo `data:image/png;base64,`, `data:image/jpeg;base64,` o `data:image/webp;base64,`. En `MessageDto.content` los mensajes nuevos son cadenas JSON; al leer registros anteriores, admitir también texto plano.
- Rust elige el modelo guardado al crear la conversación, carga el historial y asigna los roles. El predeterminado solo se consulta si se omite `llmModelId` al crearla.
- Se admite una generación a la vez por conversación en la aplicación. La petición de red se realiza fuera de la transacción. Rust guarda ambos mensajes juntos solo al recibir una respuesta válida. Si cambia el historial durante la generación, se descarta la escritura y se debe recargar la conversación.
- Repetir un envío ya confirmado devuelve el turno guardado sin llamar al proveedor. Reutilizar el mismo ID con otro contenido genera un conflicto. Si el proveedor procesó la petición pero la respuesta se perdió antes de guardar el turno, un reintento puede generar un segundo cargo.

## Verificación

Desde `src-tauri/`, ejecutar `cargo test --locked`. Las pruebas usan SQLite en memoria, un proveedor de prueba y comandos en un entorno Tauri simulado con llavero de prueba. La migración `20261229000000_chat_requests` se aplica al iniciar la aplicación y conserva los mensajes anteriores.
