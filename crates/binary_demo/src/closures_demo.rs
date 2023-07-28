///Rust 的 闭包（closures）是可以保存进变量或作为参数传递给其他函数的匿名函数。
/// 可以在一个地方创建闭包，然后在不同的上下文中执行闭包运算。不同于函数，闭包允许捕获调用者作用域中的值
/// ***
use std::thread;
use std::time::Duration;

#[allow(dead_code, unused_variables)]
#[test]
pub fn closures_test() {
    let simulated_user_specified_value = 10;
    let simulated_random_number = 7;

    generate_workout(simulated_user_specified_value, simulated_random_number);
}
#[allow(unused)]
fn generate_workout(intensity: u32, random_number: u32) {
    //闭包的定义以一对竖线（|）开始，在竖线中指定闭包的参数,
    // 如果有多于一个参数，可以使用逗号分隔，比如 |param1, param2|
    //参数之后是存放闭包体的大括号 —— 如果闭包体只有一行则大括号是可以省略的。大括号之后闭包的结尾，
    // 需要用于 let 语句的分号。因为闭包体的最后一行没有分号（正如函数体一样），
    // 所以闭包体（num）最后一行的返回值作为调用闭包时的返回值 。
    // 注意这个 let 语句意味着 expensive_closure 包含一个匿名函数的 定义，不是调用匿名函数的 返回值
    let expensive_closure = |num| {
        println!("calculating slowly...");
        thread::sleep(Duration::from_secs(2));
        num
    };

    if intensity < 25 {
        println!("Today, do {:?} pushups!", expensive_closure(intensity));
        println!("Next, do {:?} situps!", expensive_closure(intensity));
    } else if random_number == 3 {
        println!("Take a break today! Remember to stay hydrated!");
    } else {
        println!("Today, run for {:?} minutes!", expensive_closure(intensity));
    }
}

//闭包会捕获其环境,可以捕获其环境并访问其被定义的作用域的变量
#[allow(dead_code)]
#[test]
fn test() {
    let x = 4;

    let equal_to_x = |z| z == x;

    let y = 4;

    assert!(equal_to_x(y));
}
