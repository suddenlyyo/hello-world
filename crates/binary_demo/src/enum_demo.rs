//基础枚举
enum Direction {
    North,
    South,
    East,
    West,
}
//携带数据的变体
enum WebEvent {
    PageLoad,       // 无数据
    KeyPress(char), // 单个字符
    Paste(String),            // String类型
    Click { x: i64, y: i64 }, // 匿名结构体
}
//模式匹配
fn handle_event(event: WebEvent) {
    match event {
        WebEvent::PageLoad => println!("Page loaded"),
        WebEvent::KeyPress(c) => println!("Pressed key: {c}"),
        WebEvent::Click { x, y } => println!("Clicked at ({x}, {y})"),
        WebEvent::Paste(s) => println!("Pasted text: {s}"),
    }
}

fn describe_direction(dir: Direction) -> &'static str {
    match dir {
        Direction::North => "Up",
        Direction::South => "Down",
        Direction::East => "Right",
        Direction::West => "Left",
    }
}
