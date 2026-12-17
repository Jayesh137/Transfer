declare module "libheif-js/libheif-wasm/libheif-bundle.mjs" {
  // Emscripten build of libheif; only the parts Transfer uses.
  const factory: () => any;
  export default factory;
}
