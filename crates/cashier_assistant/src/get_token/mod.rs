use reqwest::blocking::{Client, RequestBuilder};
use serde_derive::Deserialize;
use serde_json::{from_str, json, to_string, Value};
use std::collections::HashMap;
use std::num::ParseIntError;
use std::str::FromStr;

// `derive` 属性会自动创建所需的实现，使这个 `struct` 能使用 `fmt::Debug` 打印。
#[derive(Deserialize, Debug)]
pub struct AccessToken {
    pub access_token: String,
    pub err_code: i64,
    pub err_msg: String,
    pub expires_in: i64,
}
impl ToString for AccessToken {
    fn to_string(&self) -> String {
        format!("{:?}", self)
    }
}

impl FromStr for AccessToken {
    type Err = ParseIntError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let json: Value = from_str(s).expect("get_token出参解析json错误");

        let access_token = json["accessToken"].to_string();
        let err_code = json["errcode"].to_string().parse::<i64>()?;
        let err_msg = json["errmsg"].to_string();
        let expires_in = json["expiresIn"].to_string().parse::<i64>()?;
        Ok(AccessToken {
            access_token,
            err_code,
            err_msg,
            expires_in,
        })
    }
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
pub fn request_get_token(json_string: &str) -> Result<(AccessToken), Box<dyn std::error::Error>> {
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
    println!("请求入参->{:?}", json_str);
    // 将 JSON 字符串转换为 HashMap
    map = from_str(&json_str).unwrap();

    let url = &api_url;
    //执行http post 请求
    let client = Client::new();
    let response = client.post(url).json(&map).send()?;

    //println!("Response status: {}", response.status());
    let body = response.text()?;
    println!("获取token出参: {:#?}", body);
    let token = body.parse::<AccessToken>()?;
    Ok(token)
}
