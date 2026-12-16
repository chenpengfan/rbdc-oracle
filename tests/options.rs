use rbdc::db::ConnectOptions;
use rbdc_oracle::OracleConnectOptions;

#[test]
fn test_set_uri() {
    let mut options = OracleConnectOptions::default();
    options
        .set_uri("oracle://scott:tiger@localhost:1521/XE")
        .expect("set uri");

    assert_eq!(options.username, "scott");
    assert_eq!(options.password, "tiger");
    assert_eq!(options.connect_string, "//localhost:1521/XE");
}

#[test]
fn test_default_builder() {
    let options = OracleConnectOptions::new()
        .username("user")
        .password("pwd")
        .connect_string("//db/service");

    assert_eq!(options.username, "user");
    assert_eq!(options.password, "pwd");
    assert_eq!(options.connect_string, "//db/service");
    assert_eq!(options.statement_cache_capacity, 100);
    assert_eq!(options.row_channel_size, 50);
    assert_eq!(options.command_channel_size, 50);
}

#[test]
fn test_with_credentials() {
    let options = OracleConnectOptions::with_credentials("user", "pwd", "//db/service");

    assert_eq!(options.username, "user");
    assert_eq!(options.password, "pwd");
    assert_eq!(options.connect_string, "//db/service");
    assert_eq!(options.statement_cache_capacity, 100);
    assert_eq!(options.row_channel_size, 50);
    assert_eq!(options.command_channel_size, 50);
}

#[test]
fn test_set_uri_percent_decodes_credentials() {
    let mut options = OracleConnectOptions::default();
    options
        .set_uri("oracle://sc%40tt%20admin:a%20b%3Ac@localhost:1521/XE")
        .expect("set uri");

    assert_eq!(options.username, "sc@tt admin");
    assert_eq!(options.password, "a b:c");
    assert_eq!(options.connect_string, "//localhost:1521/XE");
}

#[test]
fn test_set_uri_percent_decodes_utf8() {
    let mut options = OracleConnectOptions::default();
    options
        .set_uri("oracle://user:%E4%B8%AD%E6%96%87@localhost:1521/XE")
        .expect("set uri");

    assert_eq!(options.username, "user");
    assert_eq!(options.password, "中文");
}

#[test]
fn test_set_uri_rejects_invalid_percent_encoded_utf8() {
    let mut options = OracleConnectOptions::default();
    let err = options
        .set_uri("oracle://user:%FF@localhost:1521/XE")
        .expect_err("invalid percent-encoded utf8 must fail");

    assert!(
        err.to_string().contains("password"),
        "unexpected error: {err}"
    );
}
