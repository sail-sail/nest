/**
 * 沙箱 iframe 的兜底垫片, 必须在任何业务模块之前求值。
 *
 * MCP App 的 iframe 没有 `allow-same-origin`, 文档是不透明源: 一碰 `localStorage`
 * 就抛 SecurityError。而 pc 的 store 是模块作用域直接用 `useStorage(localStorage)`
 * (不是 defineStore), 所以只要 import 到 `@/store/*`, 整个模块图当场炸掉。
 *
 * 这里换成内存版 Storage: 语义够用(同一个 widget 生命周期内共享), 又不需要同源。
 */

function memoryStorage(): Storage {
  const map = new Map<string, string>();
  const storage = {
    get length() {
      return map.size;
    },
    clear() {
      map.clear();
    },
    getItem(key: string) {
      return map.has(key) ? map.get(key)! : null;
    },
    key(index: number) {
      return Array.from(map.keys())[index] ?? null;
    },
    removeItem(key: string) {
      map.delete(key);
    },
    setItem(key: string, value: string) {
      map.set(key, String(value));
    },
  };
  return storage as Storage;
}

function usable(name: "localStorage" | "sessionStorage") {
  try {
    const storage = (globalThis as any)[name] as Storage;
    storage.setItem("__rust_probe__", "1");
    storage.removeItem("__rust_probe__");
    return true;
  } catch {
    return false;
  }
}

for (const name of ["localStorage", "sessionStorage"] as const) {
  if (!usable(name)) {
    Object.defineProperty(globalThis, name, {
      value: memoryStorage(),
      configurable: true,
      writable: true,
    });
  }
}
