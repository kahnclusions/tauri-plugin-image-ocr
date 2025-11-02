import { invoke } from "@tauri-apps/api/core";

export async function recognize(value: string): Promise<string | null> {
  return await invoke<{ value?: string }>("plugin:image-ocr|recognize", {
    payload: {
      value,
    },
  }).then((r) => (r.value ? r.value : null));
}
