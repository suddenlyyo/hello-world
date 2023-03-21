use std::collections::HashMap;
use std::io;
use std::time::Duration;
use serde_json::{from_str, to_string, Value};
use serde_derive::Deserialize;

// `derive` 属性会自动创建所需的实现，使这个 `struct` 能使用 `fmt::Debug` 打印。
#[derive(Deserialize, Debug)]
pub struct AccessToken {
    pub access_token: String,
    pub err_code: i64,
    pub err_msg: String,
    pub expires_in: i64,
}


/*pub  fn get_token(trade_param: &str) -> Result<AccessToken, Box<dyn std::error::Error>> {
    futures::executor::block_on(async move {
        RUNTIME.spawn(async move {
            //字符串转json
            let request: Value = serde_json::from_str(trade_param)?;
            //空判断
            if request["gatewayUrl"].to_string().is_empty() { panic!("网关地址不能为空") }
            if request["appId"].to_string().is_empty() { panic!("应用ID不能为空") }
            if request["secret"].to_string().is_empty() { panic!("应用密钥不能为空") }
            if request["ployCode"].to_string().is_empty() { panic!("策略编码不能为空") }
            //解析json入参拼接请求地址并打印显示
            let mut api_url = request["gatewayUrl"].as_str().unwrap().to_string();
            //判断传入的地址是否包含斜杠或转义的斜杠
            if api_url.ends_with("/") || api_url.ends_with("\\")
            {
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
            //执行http post 请求
            let client = reqwest::Client::new();
            let res = client.post(&api_url).json(&map).send().await?;
            //println!("{:#?}", res);
            let body = res.text().await?;
            println!("获取token结果->{:?}", body);
            let token: AccessToken = serde_json::from_str(body.as_str())?;
            Ok(token)
        }).await.unwrap()
    })
}*/