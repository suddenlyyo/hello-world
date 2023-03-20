use std::collections::HashMap;

use serde_json::{Map, Value};

// 该属性用于隐藏对未使用代码的警告。
#[allow(dead_code)]
#[test]
pub async fn request_get_token() -> Result<(), Box<dyn std::error::Error>> {
    let json_string = "{
	\"gatewayUrl\": \"https://api.test.zcareze.com\",
	\"appId\": \"zcNe1LOUgrdl8aAfk5\",
	\"secret\": \"fe512bb90d520906d47ee8245fd46e9d\",
	\"ployCode\": \"05\"}";
    let parsed: Value = serde_json::from_str(json_string).unwrap();
    let request: &Map<String, Value> = parsed.as_object().unwrap();
    let token_url = "ogi/auth/token/getAssistantToken";
    let mut api_url = String::new();
    if request.contains_key("gatewayUrl") {
        let gateway_url = request.get("gateway_url");
        api_url = gateway_url.unwrap().to_string() + token_url;
    }

    let mut map = HashMap::new();
    map.insert("appId", "zcNe1LOUgrdl8aAfk5");
    map.insert("appSecret", "fe512bb90d520906d47ee8245fd46e9d");
    //0-收银助手 1-自助机
    map.insert("kind", "0");

    let client = reqwest::Client::new();
    let res = client.post(&api_url)
        .json(&map)
        .send().await.unwrap();
    //println!("{:#?}", res);
    let body = res.text().await.unwrap();
    println!("获取token结果:{}", body);
    Ok(())
}