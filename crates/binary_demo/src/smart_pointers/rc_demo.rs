use std::rc::Rc;

/// # Rc<T> 引用计数智能指针---注意:Rc<T> 只能用于单线程场景
///```
///大部分情况下所有权是非常明确的：可以准确地知道哪个变量拥有某个值。然而，有些情况单个值可能会有多个所有者.
/// 为了启用多所有权，Rust 有一个叫做 Rc<T> 的类型。其名称为 引用计数（reference counting）的缩写。
/// 引用计数意味着记录一个值引用的数量来知晓这个值是否仍在被使用。
/// 如果某个值有零个引用，就代表没有任何有效引用并可以被清理
///```
#[derive(Debug)]
enum ListRc {
    Cons(i32, Rc<ListRc>),
    Nil,
}

///列表 a 包含 5 之后是 10，之后是另两个列表：b 从 3 开始而 c 从 4 开始。b 和 c 会接上包含 5 和 10 的列表 a。换句话说，这两个列表会尝试共享第一个列表所包含的 5 和 10
///```
/// 需要使用 use 语句将 Rc<T> 引入作用域，因为它不在 prelude 中。在 main 中创建了存放 5 和 10 的列表并将其存放在 a 的新的 Rc<List> 中。接着当创建 b 和 c 时，调用 Rc::clone 函数并传递 a 中 Rc<List> 的引用作为参数。
///也可以调用 a.clone() 而不是 Rc::clone(&a)，不过在这里 Rust 的习惯是使用 Rc::clone。Rc::clone 的实现并不像大部分类型的 clone 实现那样对所有数据进行深拷贝。Rc::clone 只会增加引用计数，这并不会花费多少时间。深拷贝可能会花费很长时间。通过使用 Rc::clone 进行引用计数，可以明显的区别深拷贝类的克隆和增加引用计数类的克隆。当查找代码中的性能问题时，只需考虑深拷贝类的克隆而无需考虑 Rc::clone 调用。
///```
#[test]
fn rc_demo() {
    use crate::smart_pointers::rc_demo::ListRc::{Cons, Nil};
    let a = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
    let b = Cons(3, Rc::clone(&a));
    let c = Cons(4, Rc::clone(&a));
    println!("a after = {:?}", a);
    println!("b after = {:?}", b);
    println!("c after = {:?}", c);
}
///# 克隆 Rc<T> 会增加引用计数
///```
///在程序中每个引用计数变化的点，会打印出引用计数，其值可以通过调用 Rc::strong_count 函数获得
/// ````
#[test]
fn rc_count_demo() {
    use crate::smart_pointers::rc_demo::ListRc::{Cons, Nil};
    let a = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
    println!("count after creating a = {}", Rc::strong_count(&a));
    let _b = Cons(3, Rc::clone(&a));
    println!("count after creating b = {}", Rc::strong_count(&a));
    {
        let _c = Cons(4, Rc::clone(&a));
        println!("count after creating c = {}", Rc::strong_count(&a));
    }
    println!("count after c goes out of scope = {}", Rc::strong_count(&a));
}

#[test]
fn rc_count_demo_2() {
    // 创建一个 Rc 指针，指向一个整数
    let data = Rc::new(42);

    // 克隆 Rc 指针，增加引用计数
    let data_clone1 = Rc::clone(&data);
    let data_clone2 = Rc::clone(&data);

    // 输出引用计数
    println!("Reference count after cloning: {}", Rc::strong_count(&data));

    // 使用数据
    println!("Data: {}", data);
    println!("Data clone 1: {}", data_clone1);
    println!("Data clone 2: {}", data_clone2);

    // 当 data_clone1 和 data_clone2 离开作用域时，引用计数会减少
    // 当引用计数为 0 时，数据会被自动清理
}
