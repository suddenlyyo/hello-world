/// # 宏（Macro）指的是 Rust 中一系列的功能。
/// 使用 `macro_rules!` 的声明（Declarative）宏，和三种过程（Procedural）宏：
/// - 自定义 `#[derive]` 宏在结构体和枚举上指定通过 `derive` 属性添加的代码
/// - 类属性（Attribute-like）宏定义可用于任意项的自定义属性
/// - 类函数宏看起来像函数不过作用于作为参数传递的 token
/// ## 用途说明
///
/// | 指示符       | 类型           | 用途                                                         |
/// | ------------- | -------------- | ------------------------------------------------------------ |
/// | `$ident`      | 标识符         | 匹配一个标识符（例如变量名或函数名）                         |
/// | `$expr`       | 表达式         | 匹配任意表达式                                               |
/// | `$stmt`       | 语句           | 匹配任意语句                                                 |
/// | `$ty`         | 类型           | 匹配任意类型                                                 |
/// | `$pat`        | 模式           | 匹配任意模式（例如函数参数）                                 |
/// | `$path`       | 路径           | 匹配模块路径或类型路径                                       |
/// | `$item`       | 项             | 匹配任意项（例如函数、结构体、枚举等）                       |
/// | `$vis`        | 可见性         | 匹配可见性修饰符（例如 `pub` 或 `crate`）                    |
/// | `$lifetime`   | 生命周期       | 匹配生命周期标识符                                           |
/// | `$tt`         | 令牌树         | 匹配任意令牌树，可以包含多个令牌                             |
/// | `$crate`      | 特殊路径       | 匹配当前 crate 的路径                                        |
/// | `$block`      | 块             | 匹配代码块 `{ ... }`                                         |
/// | `$meta`       | 元数据         | 匹配元数据（例如属性）                                       |
/// | `$literal`    | 字面量         | 匹配字面量（例如 `42` 或 `"hello"`）                         |              |               |
///
/// 宏在参数列表中可以使用 + 来表示一个参数可能出现一次或多次，使用 * 来表示该参数可能出现零次或多次.
/// #[macro_export] 标注说明，只要将定义了宏的 crate 引入作用域，宏就应当是可用的。如果没有该标注，这个宏就不能被引入作用域
//宏 指示符使用示例
// block指示符 使用示例
#[macro_export]
macro_rules! execute_and_log {
    //接受一个代码块作为参数，执行该代码块，并打印出开始和结束的日志信息。
    ($block:block) => {{
        println!("Starting execution...");
        let result = $block;
        println!("Execution finished.");
        result
    }};
}
#[test]
fn test_execute_and_log() {
    let value = execute_and_log!({
        // 这个代码块将被执行
        println!("Inside the block.");
        42 // 返回值
    });

    println!("The result was: {}", value);
}

//expr指示符 使用示例
#[macro_export]
macro_rules! add_one {
    // 接受一个表达式作为参数，返回该表达式加1的结果。
    ($expr:expr) => {
        $expr + 1
    };
}
#[test]
fn test_add_one() {
    let x = 5;
    let y = add_one!(x);

    assert_eq!(y, 6);
}
//ident 指示符使用示例(用于变量名或函数名)
#[macro_export]
macro_rules! define_and_initialize {
    //接受一个变量名和一个初始值，然后定义并初始化该变量
    ($var:ident, $value:expr) => {
        let $var = $value;
    };
}
#[test]
fn test_define_and_initialize() {
    define_and_initialize!(my_var, 42);

    println!("The value of my_var is: {}", my_var);
}

macro_rules! define_function {
    //接受一个函数名和一个函数体，然后定义并实现该函数
    //星号 * 表明这部分可以出现零次或多次，意味着函数体可以为空或者包含任意数量的语句
    ($func_name:ident, $($body:tt)*) => {
        fn $func_name() {
            $($body)*
        }
    };
}
#[test]
fn test_define_function() {
    define_function!(greet, {
        println!("Hello, world!");
    });

    greet(); // 调用定义的函数
}

// `min!` 将求出任意数量的参数的最小值。
#[macro_export]
macro_rules! find_min {
    // 基本情形：
    ($x:expr) => ($x);
    // `$x` 后面跟着至少一个 `$y,`
    ($x:expr, $($y:expr),+) => (
        // 对 `$x` 后面的 `$y` 们调用 `find_min!`
        std::cmp::min($x, find_min!($($y),+))
    )
}
#[test]
fn test_find_min() {
    println!("{}", find_min!(1u32));
    println!("{}", find_min!(1u32 + 2, 2u32));
    println!("{}", find_min!(5u32, 2u32 * 3, 4u32));
}

mod derives {
    // 自定义 derive
    #[derive(Debug)]
    struct Foo;
    #[derive(Debug)]
    struct Bar(i32);
}
