use std::fmt;

/// # 结构体
/// ```text
/// 结构体（structure，缩写成 struct）有 3 种类型，使用 struct 关键字来创建：
/// 元组结构体（tuple struct），事实上就是具名元组而已。
///经典的 C 语言风格结构体（C struct）。
/// 单元结构体（unit struct），不带字段，在泛型中很有用。
/// ```
/// ***
// 单元结构体
#[allow(dead_code)]
struct Unit;

// 元组结构体
struct Pair(i32, f32);

// 带有两个字段的结构体
struct Point {
    x: f32,
    y: f32,
}

// 结构体可以作为另一个结构体的字段
#[allow(dead_code)]
struct Rectangle {
    // 可以在空间中给定左上角和右下角在空间中的位置来指定矩形。
    top_left: Point,
    bottom_right: Point,
}

///`derive` 属性会自动创建所需的实现，使这个 `struct` 能使用 `fmt::Debug` 打印。
#[derive(Debug)]
// 该属性用于隐藏对未使用代码的警告。
#[allow(dead_code)]
struct Person {
    name: String,
    age: u8,
}

// 类似地对 `Person` 实现 `Display`
impl fmt::Display for Person {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // 自定义格式，使得仅显示 `name` 和 `age` 的值。
        write!(f, "name: {}, age: {}", self.name, self.age)
    }
}

// 该属性用于隐藏对未使用代码的警告。
#[allow(dead_code)]
#[test]
pub fn display_person() {
    let name = String::from("Peter");
    let age = 27;
    let peter = Person { name, age };
    //以 Debug 方式打印结构体
    // 普通打印
    println!("普通打印 Debug方式->{:?}", peter);
    // 美化打印
    println!("美化打印 Debug方式->{:#?}", peter);
    //display 方式打印
    println!("display方式打印->{}", peter);
    //dbg宏控制台错误流输出,调用 dbg!宏会打印到标准错误控制台流（stderr），而不是 println!，后者会打印到标准输出控制台流（stdout）
    print!("dbg方式打印:");
    dbg!(peter);

    let point: Point = Point { x: 10.3, y: 0.4 };

    // 访问 point 的字段
    println!("point coordinates: ({}, {})", point.x, point.y);

    // 使用结构体更新语法创建新的 point，
    // 这样可以用到之前的 point 的字段
    let bottom_right = Point { x: 5.2, ..point };

    // `new_point.y` 与 `point.y` 一样，因为这个字段就是从 `point` 中来的
    println!("second point: ({}, {})", bottom_right.x, bottom_right.y);

    // 使用 `let` 绑定来解构 point
    let Point {
        x: left_edge,
        y: top_edge,
    } = point;

    let _rectangle = Rectangle {
        // 结构体的实例化也是一个表达式
        top_left: Point {
            x: left_edge,
            y: top_edge,
        },
        bottom_right,
    };

    // 实例化一个单元结构体
    let _unit = Unit;

    // 实例化一个元组结构体
    let pair = Pair(1, 0.1);

    // 访问元组结构体的字段
    println!("pair contains {:?} and {:?}", pair.0, pair.1);

    // 解构一个元组结构体
    let Pair(integer, decimal) = pair;

    println!("pair contains {:?} and {:?}", integer, decimal);
}
