use oracle::sql_type::OracleType;
use rbdc::datetime::DateTime;
use rbdc_oracle::decode::Decode;
use rbdc_oracle::{OracleArgumentValue, OracleArguments, OracleTypeInfo, OracleValue};
use rbs::Value;
use std::str::FromStr;

fn decode_value(text: &str, oracle_type: OracleType) -> Value {
    let value = OracleValue::new(
        Some(text.to_owned()),
        None,
        OracleTypeInfo::from_oracle_type(oracle_type),
        false,
    );
    Value::decode(value.as_ref()).expect("decode value")
}

#[test]
fn test_compat_encode_bool_matches_old_driver() {
    let args = OracleArguments::from_args(vec![Value::Bool(true)]).expect("encode bool");
    assert!(matches!(
        args.values(),
        [OracleArgumentValue::String(v)] if v == "true"
    ));
}

#[test]
fn test_compat_encode_timestamp_matches_old_driver() {
    let args = OracleArguments::from_args(vec![Value::Ext("Timestamp", Box::new(Value::U64(42)))])
        .expect("encode timestamp");

    assert!(matches!(
        args.values(),
        [OracleArgumentValue::Timestamp(42)]
    ));
}

#[test]
fn test_compat_decode_number_integer() {
    let value = OracleValue::new(
        Some("123".to_owned()),
        None,
        OracleTypeInfo::from_oracle_type(OracleType::Number(3, 0)),
        false,
    );

    let decoded = Value::decode(value.as_ref()).expect("decode integer");
    assert_eq!(decoded, Value::I32(123));
}

#[test]
fn test_compat_decode_number_decimal() {
    let value = OracleValue::new(
        Some("123.45".to_owned()),
        None,
        OracleTypeInfo::from_oracle_type(OracleType::Number(5, 2)),
        false,
    );

    let decoded = Value::decode(value.as_ref()).expect("decode decimal");
    assert_eq!(
        decoded,
        Value::String("123.45".to_owned()).into_ext("Decimal")
    );
}

#[test]
fn test_compat_decode_blob() {
    let value = OracleValue::new(
        None,
        Some(vec![1, 2, 3]),
        OracleTypeInfo::from_oracle_type(OracleType::BLOB),
        false,
    );

    let decoded = Value::decode(value.as_ref()).expect("decode blob");
    assert_eq!(decoded, Value::Binary(vec![1, 2, 3]));
}

#[test]
fn test_compat_decode_int64_uses_i64() {
    let decoded = decode_value("3000000000", OracleType::Int64);
    assert_eq!(decoded, Value::I64(3_000_000_000));
}

#[test]
fn test_compat_decode_timestamp() {
    let text = "2023-05-06 07:08:09.123456";
    let decoded = decode_value(text, OracleType::Timestamp(6));
    assert_eq!(
        decoded,
        Value::from(DateTime::from_str(text).expect("parse datetime"))
    );

    let text = "2023-05-06 07:08:09";
    let decoded = decode_value(text, OracleType::Timestamp(0));
    assert_eq!(
        decoded,
        Value::from(DateTime::from_str(text).expect("parse datetime"))
    );
}

#[test]
fn test_compat_decode_timestamp_with_time_zone() {
    let decoded = decode_value(
        "2023-05-06 08:08:09.123456 +08:00",
        OracleType::TimestampTZ(6),
    );
    assert_eq!(
        decoded,
        Value::String("2023-05-06T08:08:09.123456+08:00".to_owned()).into_ext("DateTime")
    );
}

#[test]
fn test_compat_decode_timestamp_with_local_time_zone() {
    let decoded = decode_value(
        "2023-05-06 02:08:09.123456 -05:00",
        OracleType::TimestampLTZ(6),
    );
    assert_eq!(
        decoded,
        Value::String("2023-05-06T02:08:09.123456-05:00".to_owned()).into_ext("DateTime")
    );
}
