use std::fs::File;
use std::io;
use std::io::{ErrorKind, Read};

//运行“RUST_BACKTRACE=1 cargo run”可以看到错误回溯的详细信息

#[allow(dead_code, unused_variables)]
/// 处理 Result 的例子
pub fn panic_demo_result() {
    let f = File::open("hello.txt");

    let f = match f {
        Ok(file) => file,
        Err(error) => {
            panic!("Problem opening the file: {:?}", error)
        }
    };
}
#[allow(dead_code, unused_variables)]
/// 匹配不同的错误
pub fn panic_demo_match() {
    // let f = File::open("hello.txt");
    //
    // let f = match f {
    //     Ok(file) => file,
    //     Err(error) => match error.kind() {
    //         ErrorKind::NotFound => match File::create("hello.txt") {
    //             Ok(fc) => fc,
    //             Err(e) => panic!("Problem creating the file: {:?}", e),
    //         },
    //         other_error => panic!("Problem opening the file: {:?}", other_error),
    //     },
    // };
    //上面注释部分更好的写法
    let f = File::open("hello.txt").unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            File::create("hello.txt").unwrap_or_else(|error| {
                panic!("Problem creating the file: {:?}", error);
            })
        } else {
            panic!("Problem opening the file: {:?}", error);
        }
    });
}

#[allow(dead_code, unused_variables)]
///恐慌处理，自动解开定义好的错误提示出来
pub fn panic_demo_unwrap() {
    let f1 = File::open("hello.txt").unwrap();
}

#[allow(dead_code, unused_variables)]
///恐慌处理，自定义提示信息
pub fn panic_demo_expect() {
    let f2 = File::open("hello.txt").expect("Failed to open hello.txt");
}
///传播错误
#[allow(dead_code, unused_variables)]
pub fn read_username_from_file() -> Result<String, io::Error> {
    let f = File::open("hello.txt");

    let mut f = match f {
        Ok(file) => file,
        Err(e) => return Err(e),
    };

    let mut s = String::new();

    match f.read_to_string(&mut s) {
        Ok(_) => Ok(s),
        Err(e) => Err(e),
    }
}

#[allow(dead_code, unused_variables)]
///恐慌处理，传播错误简写，类似其他语言的抛出异常
pub fn propagating_panic() -> Result<String, io::Error> {
    let mut s = String::new();
    //使用链式方法调用来进一步缩短代码
    File::open("hello.txt")?.read_to_string(&mut s)?;
    Ok(s)
}
