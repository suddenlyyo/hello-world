use std::ops;
use std::ops::Deref;
use crate::smart_pointers::List::{Cons, Nil};

///# 指针 (pointer)是一个包含内存地址的变量的通用概念.
///# 智能指针(smart pointers)是一类数据结构,它们的表现类似指针，但是也拥有额外的元数据和功能.
///```text
/// 智能指针的概念并非 Rust独有:其起源于 C++,也存在于其他语言中。Rust 标准库中不同的智能指针提供了多于引用的额外功能.
/// 在Rust中,普通引用和智能指针的一个额外的区别是引用是一类只借用数据的指针;相反,在大部分情况下,智能指针拥有它们指向的数据.
/// ```
///## String和Vec<T>这些类型都属于智能指针,因为它们拥有一些数据并允许你修改它们.
/// ```text
/// 它们也带有元数据(比如它们的容量)和额外的功能或保证(String 的数据总是有效的 UTF-8 编码).
/// ```
///# 智能指针通常使用结构体实现。
/// ```text
/// 智能指针区别于常规结构体的显著特性在于其实现了Deref和Drop trait.
/// Deref trait 允许智能指针结构体实例表现的像引用一样,这样就可以编写既用于引用、又用于智能指针的代码.
/// Drop trait 允许我们自定义当智能指针离开作用域时运行的代码.
/// ```
///# 使用 Box<T> 在堆上储存数据
///
/// ### 使用场景：
/// ```text
/// 除了数据被储存在堆上而不是栈上之外,box 没有性能损失.不过也没有很多额外的功能.
/// 当有一个在编译时未知大小的类型,而又想要在需要确切大小的上下文中使用这个类型值的时候.
/// 当有大量数据并希望在确保数据不被拷贝的情况下转移所有权的时候.
/// 当希望拥有一个值并只关心它的类型是否实现了特定 trait 而不是其具体类型的时候.
/// ```
#[test]
fn box_test() {
    //使用 box 在堆上储存一个 i32
    let b = Box::new(5);
    println!("b = {}", b);
}

///`derive` 属性会自动创建所需的实现，使这个 `List` 能使用 `fmt::Debug` 打印。
#[derive(Debug)]
enum List {
    //cons list 是一个来源于 Lisp 编程语言及其方言的数据结构。
    // 在 Lisp 中，cons 函数（“construct function" 的缩写）利用两个参数来构造一个新的列表，他们通常是一个单独的值和另一个列表。
    // cons 函数的概念涉及到更常见的函数式编程术语；“将 x 与 y 连接” 通常意味着构建一个新的容器而将 x 的元素放在新容器的开头，其后则是容器 y 的元素。
    // cons list 的每一项都包含两个元素：当前项的值和下一项。其最后一项值包含一个叫做 Nil 的值且没有下一项。
    // cons list 通过递归调用 cons 函数产生。代表递归的终止条件（base case）的规范名称是 Nil，它宣布列表的终止。
    Cons(i32, Box<List>),
    Nil,
}

#[test]
fn box_test_recursive() {
    //Box 允许创建递归类型
    //使用 cons list 来储存列表 1, 2, 3
    let list = Cons(1,
                    Box::new(Cons(2,
                                  Box::new(Cons(3,
                                                Box::new(Nil))))));
    println!("{:?}", list);
}

/// # 通过 Deref trait 将智能指针当作常规引用处理
///```text
/// 实现 Deref trait 允许我们重载 解引用运算符(dereference operator) *
/// PS:与乘法运算符或通配符相区别.
/// 通过这种方式实现 Deref trait 的智能指针可以被当作常规引用来对待,可以编写操作引用的代码并用于智能指针.
///````
#[test]
fn dereference_test() {
    //创建了一个 i32 值的引用，接着使用解引用运算符解出所引用的值
    let x = 5;
    let y = &x;
    //解出所引用的值
    let t = *y;
    assert_eq!(5, x);
    assert_eq!(5, t);
}

#[test]
fn box_dereference_test() {
    //像引用一样使用 Box<T>
    let x = 5;
    let y = Box::new(x);

    assert_eq!(5, x);
    assert_eq!(5, *y);
}

///# 自定义智能指针
/// PS:我们将要构建的 MyBox<T> 类型与真正的 Box<T> 有一个很大的区别：我们的版本不会在堆上储存数据。
/// 这个例子重点关注 Deref，所以其数据实际存放在何处，相比其类似指针的行为来说不算重要
struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

/// # 实现解引用
impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

#[test]
fn my_box_dereference_test() {
    let x = 5;
    let y = MyBox::new(x);

    assert_eq!(5, x);
    assert_eq!(5, *y);
}
/// # 函数和方法的隐式解引用强制转换
/// ```
///解引用强制转换（deref coercions）是 Rust 在函数或方法传参上的一种便利。解引用强制转换只能工作在实现了 Deref trait 的类型上。解引用强制转换将一种类型（A）隐式转换为另外一种类型（B）的引用，因为 A 类型实现了 Deref trait，并且其关联类型是 B 类型。
/// ```
///***

#[test]
fn deref_str() {

}