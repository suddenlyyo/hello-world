#[test]
#[allow(unused_variables)]
fn string_demo() {
    //创建一个空String
    let s = String::new();
    //将&str转换为 String.
    let mut s1 = String::from("1");
    //将给定的字符串切片附加到此 String的末尾
    s1.push_str("1");
    //将给定 char 的附加到此 String末尾
    s1.push('1');
    println!("s1 is {}", s1);
    let data = "1";
    //任何实现了 Display trait 的类型，字符串字面量 都可以使用to_string方法
    //String::from 函数和to_string方法是等价的
    let s2 = data.to_string();
    let s3 = s + &s2;
}

#[test]
fn format_demo() {
    //format宏测试
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = format!("{}-{}-{}", s1, s2, s3);
    println!("s is {}", s);
}

#[test]
fn string_slice_demo() {
    let s = String::from("111111");
    println!("s len is {}", s.len());
    //字符串切片语法糖
    let s1 = &s[..2];
    let s2 = &s[0..2];
    let s3 = &s[3..s.len()];
    let s4 = &s[3..];
    let s = format!("{}-{}-{}-{}", s1, s2, s3, s4);
    println!("s is {}", s);
}
