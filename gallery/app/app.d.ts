/* tslint:disable */
/* eslint-disable */

/**
 * JavaScript-facing handle returned by [`mount_rune_island`].
 *
 * Supports multiple independent islands on one page and idempotent [`Self::unmount`] (safe under
 * React `<StrictMode>` mount → unmount → remount cycles). Dropping the handle also unmounts the
 * island and removes any Rune-owned child `<canvas>`.
 */
export class JsIslandHandle {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    /**
     * Whether the underlying island is currently mounted and has not been unmounted.
     */
    is_mounted(): boolean;
    /**
     * Registered name of this island.
     */
    name(): string;
    /**
     * Unmounts the island, detaching its observers, listeners, and runtime, and removing any
     * `<canvas>` Rune created inside a container host element. Safe to call more than once.
     */
    unmount(): void;
    /**
     * Delivers a JSON-encoded props update to the island.
     *
     * Returns an error if the handle has already been unmounted or if parsing `props_json` fails.
     */
    update(props_json: string): void;
}

/**
 * Mounts the registered Rune island `name` into `element`.
 *
 * `element` may be either an `HTMLCanvasElement` (mounted directly and preserved on unmount) or a
 * container `HTMLElement` (Rune creates a `100% × 100%` child `<canvas>` and removes it on
 * unmount). Passing a container element is recommended for React `<StrictMode>` so each remount
 * receives a fresh `<canvas>`. When `props_json` is omitted (`null`/`undefined`) or blank, `"{}"`
 * is passed to the island factory.
 */
export function mount_rune_island(element: Element, name: string, props_json?: string | null): JsIslandHandle;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __rune_ensure_el_hooks: () => void;
    readonly main: (a: number, b: number) => number;
    readonly __wbg_jsislandhandle_free: (a: number, b: number) => void;
    readonly jsislandhandle_is_mounted: (a: number) => number;
    readonly jsislandhandle_name: (a: number) => [number, number];
    readonly jsislandhandle_unmount: (a: number) => void;
    readonly jsislandhandle_update: (a: number, b: number, c: number) => [number, number];
    readonly mount_rune_island: (a: any, b: number, c: number, d: number, e: number) => [number, number, number];
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___f64__wasm_bindgen_28a37ed293621019___JsValue______true_: (a: number, b: number, c: number, d: any) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___u8__u32__f32__f32______true_: (a: number, b: number, c: number, d: number, e: number, f: number) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___alloc_42d2b33bd937efdb___string__String__f32__f32__f32__alloc_42d2b33bd937efdb___vec__Vec_u32___true_: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => [number, number];
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___i32__i32__i32__i32__i32__i32__i32__true_: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => number;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___i32__i32__i32__i32__i32__i32__true_: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => number;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___u32__u32__u32__u32__u32__u32__true_: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => number;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___u32__u32__u32__u32__u32__u64__true_: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => bigint;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___alloc_42d2b33bd937efdb___string__String__alloc_42d2b33bd937efdb___string__String______true_: (a: number, b: number, c: number, d: number, e: number, f: number) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___alloc_42d2b33bd937efdb___string__String__bool______true_: (a: number, b: number, c: number, d: number, e: number) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___alloc_42d2b33bd937efdb___string__String__bool__true_: (a: number, b: number, c: number, d: number) => number;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___i32__i32__i32__true_: (a: number, b: number, c: number, d: number) => number;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___alloc_42d2b33bd937efdb___string__String______true_: (a: number, b: number, c: number, d: number) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___js_sys_7808d93f8883052___Array__web_sys_24464d335d5e2ede___features__gen_ResizeObserver__ResizeObserver______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___js_sys_7808d93f8883052___Function_fn_wasm_bindgen_28a37ed293621019___JsValue_____wasm_bindgen_28a37ed293621019___sys__Undefined___js_sys_7808d93f8883052___Function_fn_wasm_bindgen_28a37ed293621019___JsValue_____wasm_bindgen_28a37ed293621019___sys__Undefined_______true_: (a: number, b: number, c: any, d: any) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___js_sys_7808d93f8883052___Uint8Array__bool______true_: (a: number, b: number, c: any, d: number) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___js_sys_7808d93f8883052___Uint8Array__bool______true__1_: (a: number, b: number, c: any, d: number) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___wasm_bindgen_28a37ed293621019___JsValue__core_37ee0ce0c4cd57d5___result__Result_____wasm_bindgen_28a37ed293621019___JsError___true_: (a: number, b: number, c: any) => [number, number];
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___bool__wasm_bindgen_28a37ed293621019___JsValue__true_: (a: number, b: number, c: number) => any;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___bool______true_: (a: number, b: number, c: number) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___bool______true__1_: (a: number, b: number, c: number) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___js_sys_7808d93f8883052___Array______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___js_sys_7808d93f8883052___Array______true__18: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___js_sys_7808d93f8883052___Array______true__20: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___js_sys_7808d93f8883052___Array______true__21: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___js_sys_7808d93f8883052___Array______true__22: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___js_sys_7808d93f8883052___Array______true__23: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___js_sys_7808d93f8883052___Array______true__26: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___rune_gpu_e91652f1c90fce3b___webgpu__bindings__GpuUncapturedErrorEvent______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___wasm_bindgen_28a37ed293621019___JsValue______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke___web_sys_24464d335d5e2ede___features__gen_Event__Event______true_: (a: number, b: number, c: any) => void;
    readonly wasm_bindgen_28a37ed293621019___convert__closures_____invoke_______true_: (a: number, b: number) => void;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __wbindgen_exn_store: (a: number) => void;
    readonly __externref_table_alloc: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_destroy_closure: (a: number, b: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
export function releaseInstance(): void;
