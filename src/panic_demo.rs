use std::fs::File;
use std::io;
use std::io::Read;

#[allow(dead_code,unused_variables)]
#[test]
/// 恐慌处理match匹配错误
pub fn panic_demo_match() {
    let f = File::open("hello.txt");

    let f = match f {
        Ok(file) => file,
        Err(error) => {
            panic!("Problem opening the file: {:?}", error)
        }
    };

    let f1 = File::open("hello.txt").unwrap();
    let f2 = File::open("hello.txt").expect("Failed to open hello.txt");
}

#[allow(dead_code,unused_variables)]
#[test]
///恐慌处理，自动解开定义好的错误提示出来
pub fn panic_demo_unwrap() {
    let f1 = File::open("hello.txt").unwrap();
}

#[allow(dead_code,unused_variables)]
#[test]
///恐慌处理，自定义提示信息
pub fn panic_demo_expect() {
    let f2 = File::open("hello.txt").expect("Failed to open hello.txt");
}

#[allow(dead_code,unused_variables)]
#[test]
///恐慌处理，传播错误，类似其他语言的抛出异常
pub fn propagating_panic() -> Result<String, io::Error> {
    let mut s = String::new();
    //使用链式方法调用来进一步缩短代码
    File::open("hello.txt")?.read_to_string(&mut s)?;
    Ok(s)
}