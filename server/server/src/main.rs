#[tokio::main]
async fn main() {
    rustlands_server::run()
        .await
        .expect("server exited with error");
}
