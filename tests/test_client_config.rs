use openrouter_rs::client::{OpenRouterClient, DEFAULT_BASE_URL};

#[test]
fn test_client_base_url_config() {
    let mut client = OpenRouterClient::builder()
        .build()
        .expect("Failed to build client");

    // Check default
    assert_eq!(client.base_url(), DEFAULT_BASE_URL);

    // Test setter
    client.set_base_url("https://custom.api/v1");
    assert_eq!(client.base_url(), "https://custom.api/v1");

    // Test reset
    client.reset_base_url();
    assert_eq!(client.base_url(), DEFAULT_BASE_URL);
}

#[test]
fn test_client_builder_base_url() {
    let client = OpenRouterClient::builder()
        .base_url("https://builder.api/v1")
        .build()
        .expect("Failed to build client");

    assert_eq!(client.base_url(), "https://builder.api/v1");
}

#[test]
fn test_client_other_setters() {
    let mut client = OpenRouterClient::builder()
        .build()
        .expect("Failed to build client");

    // API Key
    assert_eq!(client.api_key(), None);
    client.set_api_key("test_key");
    assert_eq!(client.api_key(), Some("test_key"));
    client.clear_api_key();
    assert_eq!(client.api_key(), None);

    // Provisioning Key
    assert_eq!(client.provisioning_key(), None);
    client.set_provisioning_key("prov_key");
    assert_eq!(client.provisioning_key(), Some("prov_key"));
    client.clear_provisioning_key();
    assert_eq!(client.provisioning_key(), None);

    // HTTP Referer
    assert_eq!(client.http_referer(), None);
    client.set_http_referer("https://example.com");
    assert_eq!(client.http_referer(), Some("https://example.com"));
    client.clear_http_referer();
    assert_eq!(client.http_referer(), None);

    // X-Title
    assert_eq!(client.x_title(), None);
    client.set_x_title("My App");
    assert_eq!(client.x_title(), Some("My App"));
    client.clear_x_title();
    assert_eq!(client.x_title(), None);
}
