use std::fmt::{Debug, Display};

///trait：定义共享的行为
/// trait 告诉 Rust 编译器某个特定类型拥有可能与其他类型共享的功能。可以通过 trait 以一种抽象的方式定义共享的行为。可以使用 trait bounds 指定泛型是任何拥有特定行为的类型。
/// 注意：trait 类似于其他语言中常被称为 接口（interfaces）的功能，虽然有一些不同。

//region 定义trait
pub trait Summary {
    fn summarize(&self) -> String;
    //带有默认实现的trait,注意：如果结构体不需要重载默认实现的方法可以指定一个空的 impl 块
    fn default_impl(&self) -> String {
        String::from("(Read more...)")
    }
}

//endregion
//region 实现trait
pub struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}
impl Tweet {
    //region trait 作为参数
    pub fn notify(item: impl Summary) {
        println!("Breaking news! {}", item.summarize());
    }
    //endregion
    //region Trait Bound 语法,trait bound与泛型参数声明在一起，位于尖括号中的冒号后面。
    pub fn notify_trait_bound<T: Summary>(item: T) {
        println!("Breaking news! {}", item.summarize());
    }
    //endregion
    //region 多参数场景
    //impl Trait 很方便，适用于短小的例子。trait bound 则适用于更复杂的场景。
    // 例如，可以获取两个实现了 Summary 的参数。使用 impl Trait 的语法看起来像这样：
    pub fn notify_new(item1: impl Summary, item2: impl Summary) {}
    // 这适用于 item1 和 item2 允许是不同类型的情况（只要它们都实现了 Summary）。
    // 不过如果你希望强制它们都是相同类型呢？这只有在使用 trait bound 时才有可能：
    // 泛型 T 被指定为 item1 和 item2 的参数限制，如此传递给参数 item1 和 item2 值的具体类型必须一致。
    pub fn notify_trait_bound_new<T: Summary>(item1: T, item2: T) {}
    //endregion
    // region 通过 + 指定多个 trait bound
    //如果 notify需要显示 item 的格式化形式，同时也要使用 summarize 方法，
    // 那么 item 就需要同时实现两个不同的 trait：Display 和 Summary。这可以通过 + 语法实现：
    pub fn notify_add(item: impl Summary + Display) {}
    // + 语法也适用于泛型的 trait bound：
    //通过指定这两个 trait bound，notify 的函数体可以调用 summarize 并使用 {} 来格式化 item。
    pub fn notify_add_trait_bound<T: Summary + Display>(item: T) {}
    //endregion
    //region 通过 where 简化 trait bound
    // 然而，使用过多的 trait bound 也有缺点。每个泛型有其自己的 trait bound，
    // 所以有多个泛型参数的函数在名称和参数列表之间会有很长的 trait bound 信息，
    // 这使得函数签名难以阅读。为此，Rust 有另一个在函数签名之后的 where 从句中指定 trait bound 的语法。所以除了这么写：
    fn some_function<T: Display + Clone, U: Clone + Debug>(t: T, u: U) -> i32 {
        1
    }
    //还可以像这样使用 where 从句：
    fn some_function_where<T, U>(t: T, u: U) -> i32
    where
        T: Display + Clone,
        U: Clone + Debug,
    {
        1
    }
    // 这个函数签名就显得不那么杂乱，函数名、参数列表和返回值类型都离得很近，看起来跟没有那么多 trait bounds 的函数很像
    //endregion
    //region返回实现了 trait 的类型
    //也可以在返回值中使用 impl Trait 语法，来返回实现了某个 trait 的类型：
    fn returns_summarizable() -> impl Summary {
        Tweet {
            username: String::from("horse_ebooks"),
            content: String::from("of course, as you probably already know, people"),
            reply: false,
            retweet: false,
        }
    }
    //endregion
}

//Tweet结构体实现了Summary trait
impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!(
            "{}-{}-{}-{}",
            self.username, self.content, self.reply, self.retweet
        )
    }
}

// 调用示例
#[test]
fn trait_invoke_demo() {
    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    };

    println!("调默认实现的方法: {}", tweet.default_impl());
}
//endregion
