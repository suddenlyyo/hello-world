use serde_derive::Deserialize;
use serde_json::{from_str, to_string, Value};
use std::collections::HashMap;
use std::io;
use std::time::Duration;

// `derive` 属性会自动创建所需的实现，使这个 `struct` 能使用 `fmt::Debug` 打印。
#[derive(Deserialize, Debug)]
pub struct AccessToken {
    pub access_token: String,
    pub err_code: i64,
    pub err_msg: String,
    pub expires_in: i64,
}

pub fn add(left: usize, right: usize) -> usize {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}
// 该属性用于隐藏对未使用代码的警告。
#[allow(dead_code)]
pub async fn request_get_token() -> Result<(), Box<dyn std::error::Error>> {
    let json_string = r#"{
	"gatewayUrl": "https://api.test.zcareze.com",
	"appId": "zcsDURkEkj2UIm9A39",
	"secret": "7701aedf2674ad33df15e45fb5899874",
	"ployCode": "01"
     }"#;
    //字符串转json
    let request: Value = serde_json::from_str(json_string)?;
    //空判断
    if request["gatewayUrl"].to_string().is_empty() {
        panic!("网关地址不能为空")
    }
    if request["appId"].to_string().is_empty() {
        panic!("应用ID不能为空")
    }
    if request["secret"].to_string().is_empty() {
        panic!("应用密钥不能为空")
    }
    if request["ployCode"].to_string().is_empty() {
        panic!("策略编码不能为空")
    }
    //解析json入参拼接请求地址并打印显示
    let mut api_url = request["gatewayUrl"].as_str().unwrap().to_string();
    //判断传入的地址是否包含斜杠或转义的斜杠
    if api_url.ends_with("/") || api_url.ends_with("\\") {
        api_url.push_str("ogi/auth/token/getAssistantToken");
    } else {
        api_url.push_str("/ogi/auth/token/getAssistantToken");
    }
    println!("获取token地址->{:?}", api_url);
    //组装json请求入参
    let mut map = HashMap::new();
    map.insert("appId", request["appId"].as_str().unwrap());
    map.insert("appSecret", request["secret"].as_str().unwrap());
    //0-收银助手 1-自助机
    map.insert("kind", "0");

    // 将 HashMap 转换为 JSON 字符串
    let json_str = to_string(&map).unwrap();
    println!("请求入参->{:?}", map);
    // 将 JSON 字符串转换为 HashMap
    map = from_str(&json_str).unwrap();

    //执行http post 请求
    let client = reqwest::Client::new();
    let res = client.post(&api_url).json(&map).send().await?;
    //println!("{:#?}", res);
    let body = res.text().await?;
    println!("获取token结果->{}", body);
    Ok(())
}
