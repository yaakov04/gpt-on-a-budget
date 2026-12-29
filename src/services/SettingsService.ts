import { call } from "./tauri";

export const hasApiKey = () => call("has_api_key");
export const setApiKey = (apiKey: string) => call("set_api_key", { apiKey });
export const deleteApiKey = () => call("delete_api_key");
