//基础 C 风格枚举
enum Direction {
    North,
    South,
    East,
    West,
}

fn describe_direction(dir: Direction) -> &'static str {
    //模式匹配
    match dir {
        Direction::North => "Up",
        Direction::South => "Down",
        Direction::East => "Right",
        Direction::West => "Left",
    }
}

#[test]
fn direction_test() {
    //隐式赋值：默认从 0 开始递增
    assert_eq!(Direction::North as i32, 0);
    assert_eq!(Direction::South as i32, 1);
}

// 显式指定值
enum HttpStatus {
    Ok = 200,
    Created = 201,
    BadRequest = 400,
    Unauthorized = 401,
    Forbidden = 403,
    NotFound = 404,
}

#[test]
fn http_status_test() {
    //显式赋值：可指定任意整数值
    assert_eq!(HttpStatus::Ok as i32, 200);
}

//内存表示：默认使用最小能容纳值的整数类型
//在 Rust 中，枚举的内存表示（即枚举值在内存中如何存储）是一个重要的优化点。
//对于类C风格的枚举（即不带数据的枚举），Rust编译器会选择一个合适的整数类型来存储枚举值，这个类型的大小（占用的字节数）是能够容纳枚举中所有变体的最小整数类型
//例如，如果枚举的变体值在0到255之间，编译器可能会选择`u8`（1字节）
#[repr(u8)] // 显式指定内存表示
enum Permissions {
    Read = 1,
    Write = 2,
    Execute = 4,
}


//// 默认布局：可能重排字段优化空间
// 实际大小可能小于 C 布局
#[repr(C)] //C 交互,强制 C 兼容布局
enum CErrorCode {
    NoError = 0,
    IOError = -1,
    InvalidData = -2,
}

//携带数据的变体
enum WebEvent {
    PageLoad,                 // 无数据
    KeyPress(char),           // 单个字符
    Paste(String),            // String类型
    Click { x: i64, y: i64 }, // 匿名结构体
}
//为枚举实现方法
impl WebEvent {
    fn handle_event(&self) {
        //模式匹配
        match self {
            WebEvent::PageLoad => println!("Page loaded"),
            WebEvent::KeyPress(c) => println!("Pressed key: {c}"),
            WebEvent::Click { x, y } => println!("Clicked at ({x}, {y})"),
            WebEvent::Paste(s) => println!("Pasted text: {s}"),
        }
    }
}
