use std::cell::{Ref, RefCell, RefMut};
use std::rc::Rc;
///# 内部可变性（Interior mutability）是 Rust 中的一个设计模式，它允许你即使在有不可变引用时也可以改变数据，这通常是借用规则所不允许的。为了改变数据，该模式在数据结构中使用 unsafe 代码来模糊 Rust 通常的可变性和借用规则
///```
/// RefCell<T> 只能用于单线程场景。如果尝试在多线程上下文中使用RefCell<T>，会得到一个编译错误.
/// 如下为选择 Box<T>，Rc<T> 或 RefCell<T> 的理由：
///     Rc<T> 允许相同数据有多个所有者；Box<T> 和 RefCell<T> 有单一所有者。
///     Box<T> 允许在编译时执行不可变或可变借用检查；Rc<T>仅允许在编译时执行不可变借用检查；RefCell<T> 允许在运行时执行不可变或可变借用检查。
///     因为 RefCell<T> 允许在运行时执行可变借用检查，所以我们可以在即便 RefCell<T> 自身是不可变的情况下修改其内部的值。
/// ```
///
/// ## RefCell<T> 在运行时记录借用
/// ```text
/// 当创建不可变和可变引用时，我们分别使用 & 和 &mut 语法。对于 RefCell<T> 来说，则是 borrow 和 borrow_mut 方法，这属于 RefCell<T> 安全 API 的一部分。borrow 方法返回 Ref<T> 类型的智能指针，borrow_mut 方法返回 RefMut 类型的智能指针。Ref<T> 和 RefMut 都实现了 Deref，所以可以当作常规引用对待
/// RefCell<T> 记录当前有多少个活动的 Ref<T> 和 RefMut<T> 智能指针。每次调用 borrow，RefCell<T> 将活动的不可变借用计数加一。当 Ref<T> 值离开作用域时，不可变借用计数减一。
/// 就像编译时借用规则一样，RefCell<T> 在任何时候只允许有多个不可变借用或一个可变借用
/// ```
///
/// ## 结合 `Rc<T>` 和 `RefCell<T>` 来拥有多个可变数据所有者
///
/// 当你需要同时拥有多个所有者并且能够修改某个值的时候，可以将 `RefCell<T>` 包装在 `Rc<T>` 中。这样，即使数据是通过不可变引用共享的，你仍然可以在运行时安全地修改它
///
///
/// ```rust
///
/// #[derive(Debug)]
/// struct Person {
///     name: String,
///     friends: Vec<Rc<RefCell<Person>>>,
/// }
///
/// impl Person {
///     fn new(name: &str) -> Rc<RefCell<Person>> {
///         Rc::new(RefCell::new(Person {
///             name: name.to_string(),
///             friends: vec![],
///         }))
///     }
///
///     fn add_friend(self: Rc<RefCell<Person>>, friend: Rc<RefCell<Person>>) {
///         self.borrow_mut().friends.push(friend.clone());
///         friend.borrow_mut().friends.push(self.clone());
///     }
/// }
///
/// let alice = Person::new("Alice");
/// let bob = Person::new("Bob");
///
/// alice.clone().add_friend(bob.clone());
///
/// println!("Alice's friends: {:?}", alice.borrow().friends);
/// println!("Bob's friends: {:?}", bob.borrow().friends);
/// ```

#[test]
fn refcell_demo() {
    // 创建一个 RefCell<T> 实例，包装一个 i32 值
    let data = RefCell::new(5);

    // 不可变借用
    {
        let _borrow1: Ref<i32> = data.borrow();
        println!("Borrowed data: {}", *_borrow1);
    } // _borrow1在这里离开作用域，释放借用

    {
        // 可变借用
        let mut _borrow_mut: RefMut<i32> = data.borrow_mut();
        *_borrow_mut = 10;
        println!("Mutably borrowed data: {}", *_borrow_mut);
        // _borrow_mut在这里离开作用域，释放可变借用
    }

    // 再次不可变借用
    {
        let _borrow2: Ref<i32> = data.borrow();
        println!("Borrowed data again: {}", *_borrow2);
    } // _borrow2在这里离开作用域，释放借用
}

//内部可变性的用例：mock 对象
// 测试替身（test double）是一个通用编程概念，它代表一个在测试中替代某个类型的类型。
// mock 对象 是特定类型的测试替身，它们记录测试过程中发生了什么以便可以断言操作是正确的。
// 虽然 Rust 中的对象与其他语言中的对象并不是一回事，Rust 也没有像其他语言那样在标准库中内建 mock 对象功能，
// 不过我们确实可以创建一个与 mock 对象有着相同功能的结构体。
// 如下是一个我们想要测试的场景：我们在编写一个记录某个值与最大值的差距的库，并根据当前值与最大值的差距来发送消息。
// 例如，这个库可以用于记录用户所允许的 API 调用数量限额。
// 该库只提供记录与最大值的差距，以及何种情况发送什么消息的功能。
// 使用此库的程序则期望提供实际发送消息的机制：程序可以选择记录一条消息、发送 email、发送短信等等。
// 库本身无需知道这些细节；只需实现其提供的 Messenger trait 即可
pub trait Messenger {
    fn send(&self, msg: &str);
}

pub struct LimitTracker<'a, T: Messenger> {
    messenger: &'a T,
    value: usize,
    max: usize,
}

impl<T> LimitTracker<'_, T>
where
    T: Messenger,
{
    pub fn new(messenger: &T, max: usize) -> LimitTracker<T> {
        LimitTracker { messenger, value: 0, max }
    }

    pub fn set_value(&mut self, value: usize) {
        self.value = value;

        let percentage_of_max = self.value as f64 / self.max as f64;

        if percentage_of_max >= 1.0 {
            self.messenger.send("Error: You are over your quota!");
        } else if percentage_of_max >= 0.9 {
            self.messenger
                .send("Urgent warning: You've used up over 90% of your quota!");
        } else if percentage_of_max >= 0.75 {
            self.messenger
                .send("Warning: You've used up over 75% of your quota!");
        }
    }
}
///我们所需的 mock 对象是，调用 send 并不实际发送 email 或消息，而是只记录信息被通知要发送了。
/// 可以新建一个 mock 对象实例，用其创建 LimitTracker，
/// 调用 LimitTracker 的 set_value 方法，然后检查 mock 对象是否有我们期望的消息
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    struct MockMessenger {
        sent_messages: RefCell<Vec<String>>,
    }

    impl MockMessenger {
        fn new() -> MockMessenger {
            MockMessenger { sent_messages: RefCell::new(vec![]) }
        }
    }

    impl Messenger for MockMessenger {
        // 不能修改 MockMessenger 来记录消息，因为 send 方法获取了 self 的不可变引用。
        // 我们也不能参考错误文本的建议使用 &mut self 替代，
        // 因为这样 send 的签名就不符合 Messenger trait 定义中的签名了
        fn send(&self, message: &str) {
            //这正是内部可变性的用武之地！
            // 我们将通过 RefCell 来储存 sent_messages，然后 send 将能够修改 sent_messages 并储存消息
            self.sent_messages.borrow_mut().push(String::from(message));
        }
    }

    #[test]
    fn it_sends_an_over_75_percent_warning_message() {
        // --snip--
        let mock_messenger = MockMessenger::new();
        let mut limit_tracker = LimitTracker::new(&mock_messenger, 100);
        limit_tracker.set_value(75);

        assert_eq!(mock_messenger.sent_messages.borrow().len(), 1);
    }
}

//RefCell简单使用示例
mod counter {
    use super::*;
    struct Counter {
        count: RefCell<i32>,
    }

    impl Counter {
        fn new() -> Self {
            Counter { count: RefCell::new(0) }
        }

        fn increment(&self) {
            *self.count.borrow_mut() += 1;
        }

        fn get_count(&self) -> i32 {
            *self.count.borrow()
        }
    }

    #[test]
    fn test_counter() {
        let counter = Counter::new();

        counter.increment();
        counter.increment();

        println!("Count: {}", counter.get_count());
    }
}

//多引用测试
#[test]
fn more_ref_demo() {
    let x = RefCell::new(5);

    // 获取第一个不可变引用
    let b1 = x.borrow();
    // let b2 = x.borrow_mut(); // 这行会引发 panic，因为我们已经有了一个活跃的不可变引用

    // 释放第一个不可变引用
    drop(b1);

    // 现在可以获取可变引用
    {
        let mut b2 = x.borrow_mut();
        *b2 += 1;
    } // b2 的生命周期在这里结束，释放可变引用

    let b3 = x.borrow(); // 再次获取不可变引用
    println!("The value of x is: {}", *b3);
}

#[derive(Debug)]
enum List {
    Cons(Rc<RefCell<i32>>, Rc<List>),
    Nil,
}

#[test]
fn rc_and_refcell() {
    use crate::smart_pointers::refcell_demo::List::{Cons, Nil};
    let value = Rc::new(RefCell::new(5));
    let a = Rc::new(Cons(Rc::clone(&value), Rc::new(Nil)));
    let b = Cons(Rc::new(RefCell::new(6)), Rc::clone(&a));
    let c = Cons(Rc::new(RefCell::new(10)), Rc::clone(&a));
    //borrow_mut 方法返回 RefMut<T> 智能指针，可以对其使用解引用运算符并修改其内部值。
    *value.borrow_mut() += 10;

    println!("a after = {:?}", a);
    println!("b after = {:?}", b);
    println!("c after = {:?}", c);
}

mod person {
    use std::cell::RefCell;
    use std::rc::Rc;

    struct Person {
        name: String,
        age: RefCell<i32>,
    }
    #[test]
    fn test_refcell() {
        let person = Rc::new(Person { name: "Alice".to_string(), age: RefCell::new(30) });

        let person_clone = Rc::clone(&person);

        *person_clone.age.borrow_mut() = 31;

        println!("{} is now {} years old", person.name, *person.age.borrow());
    }
}

#[test]
fn test_refcell_2() {
    // 创建一个 Rc<RefCell<T>>，包裹一个可变的整数
    let data = Rc::new(RefCell::new(42));

    // 克隆 Rc 指针，共享所有权
    let data_clone1 = Rc::clone(&data);
    let data_clone2 = Rc::clone(&data);

    // 修改数据
    *data.borrow_mut() += 10; // 通过 borrow_mut 获取可变引用
    println!("Data after first modification: {}", data.borrow());

    // 通过克隆的指针修改数据
    *data_clone1.borrow_mut() += 5;
    println!("Data after second modification: {}", data.borrow());

    // 通过另一个克隆的指针修改数据
    *data_clone2.borrow_mut() += 3;
    println!("Data after third modification: {}", data.borrow());

    // 输出最终数据
    println!("Final data: {}", data.borrow());
}
