/*use std::collections::HashMap;
use ini::Ini;
use get_token::AccessToken;

mod get_token;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_trans_handle() {
        let trade_code = "000".to_string();
        let trade_param = "cs".to_string();
        let result = trade_handle(&trade_code, &trade_param);
        println!("交易码:{},入参:{},调用结果:{}", trade_code, trade_param, result);
    }

    #[test]
    fn test_get_token() {
        let json_string = r#"{
    "gatewayUrl": "https://api.test.zcareze.com",
    "appId": "zcsDURkEkj2UIm9A39",
    "secret": "7701aedf2674ad33df15e45fb5899874",
    "ployCode": "01"
     }"#;
        let get_token = get_token::get_token(json_string);
        println!("获取token结果->{:?}", get_token);
        let token: AccessToken = match get_token {
            Ok(AccessToken) => crate::get_token::AccessToken,
            Err(error) => {
                panic!("An error occurred in getting token->{:?}", error)
            }
        };
    }
}

/**
 * 函数处理方法<br/>
 * Ps:添加注解 #[no_mangle] 是为了编译时函数方法名不会被混淆。<br/>
 * Ps: extern表示该函数是一个外部函数接口。
 */
#[no_mangle]
pub extern "C" fn trade_handle<'a>(trade_code: &'a str,trade_param : &'a str) -> &'a str {
    match trade_code {
        "000" => f00(trade_code, trade_param),
        /* "001" => f01(transcode, param),
           "002" => f02(transcode, param),*/
        _ => String::from("error trans"),
    }
}

fn f00<'a>(trade_code: &'a str, trade_param: &'a str) -> &'a str {
    let get_token = get_token::get_token(trade_param);
    let token: AccessToken = match get_token {
        Ok(get_token) => get_token,
        Err(error) => {
            panic!("An error occurred in getting token->{:?}", error)
        }
    };

    //读取zcareuPos.ini 文件
    // let conf = Ini::load_from_file("zcareuPos.ini").unwrap();
}

/*fn f01(transcode: &String, param: &String) -> String {
    let mut hello = String::from(transcode);
    hello.push_str(param);
    hello.push_str("完成调用");
    hello
}

fn f02(transcode: &String, param: &String) -> String {
    let mut hello = String::from(transcode);
    hello.push_str(param);
    hello.push_str("完成调用");
    hello
}
*/*/
