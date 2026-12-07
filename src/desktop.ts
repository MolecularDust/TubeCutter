import { invoke as tauriInvoke, isTauri } from "@tauri-apps/api/core";
import { listen as tauriListen } from "@tauri-apps/api/event";
interface DesktopBridge {
  invoke<T>(command: string, args?: Record<string, unknown>): Promise<T>;
  onJob(callback: (payload: unknown) => void): () => void;
}
declare global {
  interface Window {
    tubecutterDesktop?: DesktopBridge;
  }
}
export const isDesktop = () => Boolean(window.tubecutterDesktop) || isTauri();
export function invoke<T = unknown>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  return window.tubecutterDesktop
    ? window.tubecutterDesktop.invoke<T>(command, args)
    : tauriInvoke<T>(command, args);
}
export function listen<T>(
  event: string,
  callback: (event: { payload: T }) => void,
): Promise<() => void> {
  if (!window.tubecutterDesktop) return tauriListen<T>(event, callback);
  if (event !== "job")
    return Promise.reject(new Error("Unsupported desktop event"));
  return Promise.resolve(
    window.tubecutterDesktop.onJob((payload) =>
      callback({ payload: payload as T }),
    ),
  );
}
