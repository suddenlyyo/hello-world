use std::rc::Rc;

/// # `Rc<T>` 引用计数智能指针---注意:`Rc<T>` 只能用于单线程场景
///
/// ## 什么情况下需要使用 `Rc<T>`？
/// 为了支持多重所有权，Rust 标准库提供了 `Rc<T>` (reference counting) 类型。`Rc<T>` 用于在堆上分配数据，允许多个所有者共享同一数据。当最后一个所有者消失时，数据会被自动清理。
///
/// ## `Rc<T>` 如何工作？
/// `Rc<T>` 记录引用计数，即引用相同数据的 `Rc<T>` 实例的数量。当创建一个新的 `Rc<T>` 实例时，引用计数加一；当一个 `Rc<T>` 实例离开作用域时，引用计数减一。当引用计数变为零时，意味着没有所有者了，数据会被清理掉。
///
/// ## 使用 `Rc<T>` 共享数据
///
/// ```rust
/// use std::rc::Rc;
///
/// let data = Rc::new(5);
/// println!("Initial reference count: {}", Rc::strong_count(&data)); // 输出: Initial reference count: 1
///
/// let data1 = data.clone(); // 引用计数加一
/// println!("Reference count after clone: {}", Rc::strong_count(&data)); // 输出: Reference count after clone: 2
///
/// {
///     let data2 = data.clone(); // 引用计数加一
///     println!("Reference count after second clone: {}", Rc::strong_count(&data)); // 输出: Reference count after second clone: 3
/// } // data2 离开作用域，引用计数减一
///
/// println!("Reference count after second clone is dropped: {}", Rc::strong_count(&data)); // 输出: Reference count after second clone is dropped: 2
/// ```
///
/// ## 使用 `Rc<T>` 的限制
///
/// `Rc<T>` 只能用于单线程场景。如果尝试在多线程上下文中使用 `Rc<T>`，会得到一个编译错误。对于多线程场景，可以使用 `Arc<T>` (atomically reference counted) 类型，它是 `Rc<T>` 的线程安全版本。

#[test]
fn rc_demo() {
    // 创建一个 Rc<T> 实例，指向一个分配在堆上的 i32 值
    let a = Rc::new(5);
    println!("count after creating a = {}", Rc::strong_count(&a)); // 输出: count after creating a = 1

    // 创建一个新的 Rc<T> 实例，指向同一个堆上的值
    let _b = a.clone(); // 引用计数加一
    println!("count after creating b = {}", Rc::strong_count(&a)); // 输出: count after creating b = 2

    {
        // 再次创建一个新的 Rc<T> 实例，指向同一个堆上的值
        let _c = a.clone(); // 引用计数加一
        println!("count after creating c = {}", Rc::strong_count(&a)); // 输出: count after creating c = 3
    } // _c 离开作用域，引用计数减一

    println!("count after c goes out of scope = {}", Rc::strong_count(&a)); // 输出: count after c goes out of scope = 2
}
