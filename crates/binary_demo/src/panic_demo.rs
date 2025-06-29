use std::fs::File;
use std::io;
use std::io::{ErrorKind, Read};

//运行“RUST_BACKTRACE=1 cargo run”可以看到错误回溯的详细信息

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

///恐慌处理，自动解开定义好的错误提示出来
pub fn panic_demo_unwrap() {
    let f1 = File::open("hello.txt").unwrap();
}

///恐慌处理，自定义提示信息
pub fn panic_demo_expect() {
    let f2 = File::open("hello.txt").expect("Failed to open hello.txt");
}

///传播错误
#[allow(clippy::question_mark)] // 临时禁用检测代码中可用 ? 操作符简化错误处理但未使用的场景，并发出警告。
pub fn read_username_from_file() -> Result<String, io::Error> {
    let f = File::open("hello.txt");

    let mut f = match f {
        Ok(file) => file,
        Err(e) => return Err(e),
    };

    let mut s = String::new();

    match f.read_to_string(&mut s) {
        // Ok(_)：
        // Ok(_) 是一个模式，匹配 Result 类型的 Ok 变体。
        // _ 是一个通配符，表示我们不关心 Ok 变体的具体值。
        // Ok(s)：
        // 如果 read_to_string 成功（即返回 Ok），则执行 Ok(s)。
        // Ok(s) 返回一个新的 Result 类型，表示操作成功，并携带字符串 s。
        Ok(_) => Ok(s),
        Err(e) => Err(e),
    }
}

///恐慌处理，传播错误简写，类似其他语言的抛出异常
pub fn propagating_panic() -> Result<String, io::Error> {
    let mut s = String::new();
    //使用链式方法调用来进一步缩短代码
    File::open("hello.txt")?.read_to_string(&mut s)?;
    Ok(s)
}
