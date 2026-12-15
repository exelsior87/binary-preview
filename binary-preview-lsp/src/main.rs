mod binary;
mod hover;
mod server;

#[tokio::main]
async fn main() {
    server::run().await;
}

// D:\Workspace\binary-preview\zed-extension\target\wasm32-wasip2\debug\binary_preview.wasm
// D:\Workspace\binary-preview\zed-extension\target\zephyr.elf
// D:\Workspace\binary-preview\zed-extension\target\zephyr.map

// zed-extension\target\zephyr.elf
// ./zed-extension\target\zephyr.elf
