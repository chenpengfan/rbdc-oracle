//! Offline regression checks for the recent driver changes, exercised from the
//! example crate (the same way downstream rbatis users consume `rbdc-oracle`).

use oracle::sql_type::OracleType;
use rbdc::db::ConnectOptions;
use rbdc::datetime::DateTime;
use rbdc_oracle::decode::Decode;
use rbdc_oracle::{OracleConnectOptions, OracleTypeInfo, OracleValue};
use rbs::Value;
use std::str::FromStr;

fn decode(text: &str, oracle_type: OracleType) -> Value {
    let value = OracleValue::new(
        Some(text.to_owned()),
        None,
        OracleTypeInfo::from_oracle_type(oracle_type),
        false,
    );
    Value::decode(value.as_ref()).expect("decode value")
}

#[test]
fn uri_percent_decodes_credentials() {
    let options: OracleConnectOptions = "oracle://sc%40tt%20admin:a%20b%3Ac@localhost:1521/XE"
        .parse()
        .expect("parse oracle uri");

    assert_eq!(options.username, "sc@tt admin");
    assert_eq!(options.password, "a b:c");
    assert_eq!(options.connect_string, "//localhost:1521/XE");

    let mut options = OracleConnectOptions::default();
    options
        .set_uri("oracle://user:%E4%B8%AD%E6%96%87@localhost:1521/XE")
        .expect("set uri");
    assert_eq!(options.username, "user");
    assert_eq!(options.password, "中文");
    assert_eq!(options.connect_string, "//localhost:1521/XE");
}

#[test]
fn int64_decodes_as_i64() {
    let decoded = decode("3000000000", OracleType::Int64);
    assert_eq!(decoded, Value::I64(3_000_000_000));
}

#[test]
fn timestamp_decodes_as_datetime() {
    let text = "2023-05-06 07:08:09.123456";
    assert_eq!(
        decode(text, OracleType::Timestamp(6)),
        Value::from(DateTime::from_str(text).expect("parse datetime"))
    );
}

#[test]
fn timestamp_with_time_zone_preserves_offset() {
    assert_eq!(
        decode(
            "2023-05-06 08:08:09.123456 +08:00",
            OracleType::TimestampTZ(6)
        ),
        Value::String("2023-05-06T08:08:09.123456+08:00".to_owned()).into_ext("DateTime")
    );
}

#[test]
fn timestamp_with_local_time_zone_preserves_offset() {
    assert_eq!(
        decode(
            "2023-05-06 02:08:09.123456 -05:00",
            OracleType::TimestampLTZ(6)
        ),
        Value::String("2023-05-06T02:08:09.123456-05:00".to_owned()).into_ext("DateTime")
    );
}
