use std::cell::Cell;
/// # `Cell<T>` 和 `RefCell<T>` 的区别
///
/// `Cell<T>` 和 `RefCell<T>` 都是用于实现内部可变性的智能指针，但它们的工作原理和使用场景有所不同。
///
/// ## `Cell<T>`
///
/// `Cell<T>` 允许你在不可变引用下修改数据，但它只适用于实现了 `Copy` trait 的类型。这是因为 `Cell<T>` 内部使用了 `unsafe` 代码来绕过借用检查器，而复制类型的数据在复制时不会影响原始数据的生命周期。
///
/// ### 特点
/// - **内部可变性**：允许在不可变引用下修改数据。
/// - **限制类型**：只能用于实现了 `Copy` trait 的类型，如整数、浮点数、布尔值等。
/// - **性能**：由于使用了复制，性能较好。
///
/// ### 示例
/// ```rust
/// use std::cell::Cell;
///
/// let x = Cell::new(5);
/// println!("Initial value: {}", x.get()); // 输出: Initial value: 5
///
/// x.set(10);
/// println!("Updated value: {}", x.get()); // 输出: Updated value: 10
/// ```
///
/// ## `RefCell<T>`
///
/// `RefCell<T>` 也允许你在不可变引用下修改数据，但它可以用于任何类型，不仅仅是实现了 `Copy` trait 的类型。`RefCell<T>` 通过运行时检查来确保借用规则，如果违反了借用规则，程序会在运行时 panic。
///
/// ### 特点
/// - **内部可变性**：允许在不可变引用下修改数据。
/// - **通用类型**：可以用于任何类型，包括复杂的类型，如结构体。
/// - **运行时检查**：通过运行时检查来确保借用规则，如果违反规则，程序会在运行时 panic。
/// - **性能**：由于运行时检查，性能略低于 `Cell<T>`。
///
/// ### 示例
/// ```rust
/// use std::cell::RefCell;
///
/// let x = RefCell::new(5);
/// println!("Initial value: {}", *x.borrow()); // 输出: Initial value: 5
///
/// *x.borrow_mut() = 10;
/// println!("Updated value: {}", *x.borrow()); // 输出: Updated value: 10
/// ```
///
/// ## 主要区别
///
/// ### 类型限制
/// - **`Cell<T>`**：只能用于实现了 `Copy` trait 的类型。
/// - **`RefCell<T>`**：可以用于任何类型。
///
/// ### 运行时检查
/// - **`Cell<T>`**：没有运行时检查，完全依赖于编译时保证。
/// - **`RefCell<T>`**：有运行时检查，如果违反借用规则，程序会在运行时 panic。
///
/// ### 性能
/// - **`Cell<T>`**：由于没有运行时检查，性能更好。
/// - **`RefCell<T>`**：由于有运行时检查，性能略差。
///
/// ## 适用场景
///
/// ### 使用 `Cell<T>`
/// - **当你需要内部可变性，并且数据类型实现了 Copy trait 时**。
/// - **性能要求较高的场景**。
///
/// ### 使用 `RefCell<T>`
/// - **当你需要内部可变性，并且数据类型没有实现 Copy trait 时**。
/// - **需要在运行时动态检查借用规则的场景**。
struct SomeStruct {
    regular_field: u8,
    special_field: Cell<u8>,
}

#[test]
pub fn cell_demo() {
    let my_struct = SomeStruct { regular_field: 0, special_field: Cell::new(1) };

    let new_value = 100;

    my_struct.special_field.set(new_value);
    assert_eq!(my_struct.special_field.get(), new_value);
}
