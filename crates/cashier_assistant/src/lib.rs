use get_token::AccessToken;
use ini::Ini;
use serde_json::to_string;
use std::collections::HashMap;
use std::env::var;
use crate::config::ConfigInfo;
mod config;
mod get_token;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trans_handle() {
        let trade_code = "000".to_string();
        let trade_param = "";
        let result = trade_handle(&trade_code, &trade_param);
        println!(
            "交易码:{},\n入参:{},\n调用结果:{:#?}",
            trade_code, trade_param, result
        );
    }

    #[test]
    fn test_get_token() {
        let json_string = r#"{
    "gatewayUrl": "https://api.test.zcareze.com",
    "appId": "zcsDURkEkj2UIm9A39",
    "secret": "7701aedf2674ad33df15e45fb5899874",
    "ployCode": "01"
     }"#;

        let get_token = get_token::request_get_token(&json_string);
        let token = match get_token {
            Ok(access_token) => access_token,
            Err(error) => {
                panic!("An error occurred in getting token->{:?}", error)
            }
        };
        println!("获取token结果->{:#?}", token);
    }
}

/**
 * 函数处理方法<br/>
 * Ps:添加注解 #[no_mangle] 是为了编译时函数方法名不会被混淆。<br/>
 * Ps: extern表示该函数是一个外部函数接口。
 */
#[no_mangle]
pub extern "C" fn trade_handle<'a>(trade_code: &'a str, trade_param: &'a str) -> String {
    match trade_code {
        "000" => f00(trade_code, trade_param),
        _ => String::from("error trans"),
    }
}
static mut CONFIG: Option<&mut ConfigInfo> = None;

fn f00<'a>(trade_code: &'a str, trade_param: &'a str) -> String {
    //是否初始化
    let is_initialize = false;
    unsafe {
        let configInfo=CONFIG?;
        d
    }

    //获取统一支付平台token
    //todo 待修改为验证是否失效才获取而不是每次都获取
    let get_token = get_token::request_get_token(trade_param);
    let token: AccessToken = match get_token {
        Ok(access_token) => access_token,
        Err(error) => {
            panic!("获取统一支付平台token时发生错误->{:?}", error)
        }
    };
    //初始化配置获取地址
    let init_url="/ogi/pay/getProxyPayInfo";
    //读取zcareuPos.ini 文件
    // let conf = Ini::load_from_file("zcareuPos.ini").unwrap();
}
