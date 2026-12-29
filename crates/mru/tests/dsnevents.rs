use mru::dsn::events;

#[tokio::test]
async fn test_fetch() {
    let _ = events::fetch_dsn_events().await.unwrap();
}
