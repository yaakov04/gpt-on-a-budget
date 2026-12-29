import type { ModelDto } from "../interfaces/TauriContracts";
import { call, safeId } from "./tauri";

function fromDto(model: ModelDto) {
    return {
        id: safeId(model.id),
        providerId: safeId(model.provider_id),
        modelName: model.model_name,
        isDefault: model.is_default,
    };
}

export type Model = ReturnType<typeof fromDto>;

export async function getAvailableModels() {
    return (await call("get_available_models")).map(fromDto);
}

export async function getDefaultModel() {
    return fromDto(await call("get_default_model"));
}

export function setDefaultModel(modelId: number) {
    return call("set_default_model", { modelId });
}
