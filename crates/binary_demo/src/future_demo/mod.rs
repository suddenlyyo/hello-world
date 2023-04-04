use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};
/// # Rust异步
/// ```
/// Rust中的异步编程是通过async/await语法实现的。该语法使得开发者可以使用类似于同步代码的方式来编写非阻塞的异步代码。Rust的异步编程依赖于Future trait和Tokio等异步运行时库，它们提供了基本的异步操作和事件循环机制。Rust的异步编程还提供了一种称为"async streams"的特殊类型，用于处理流式数据。
/// 在Rust中，Future是一个trait，用于表示异步计算的结果。它可以被认为是一种轻量级的协程（coroutine）或者是一个异步操作的句柄。通过Future trait，开发者可以将异步计算分解为多个步骤，每个步骤都是一个Future实例，这些Future可以并发执行，从而提高代码的效率。
/// Future提供了一些基本的方法来处理异步计算的结果，例如map、and_then、join等。在Rust中，通常使用async/await语法来创建Future，使得异步代码可以像同步代码一样易于编写和阅读。同时，Rust还提供了一些异步运行时库，例如Tokio和async-std，用于管理异步任务和事件循环等底层细节。
///在Rust中，可以使用async/await语法创建Future，并通过实现Future trait的方式自定义一个Future。要实现Future trait，需要定义两个方法：poll和then。其中poll方法用于检查异步计算是否完成，然后返回计算结果或者表示异步计算未完成；then方法用于将异步计算的结果转换为另一个Future。
/// 具体来说，poll方法会返回Poll枚举类型，该枚举类型有两个值：Ready和Pending。如果异步计算已经完成，poll方法应该返回Ready并携带计算结果；如果异步计算还未完成，poll方法应该返回Pending。在后者的情况下，Future将被放入事件循环中，等待下一次轮询。
///```


//以下是一个简单的示例，展示如何实现一个Future，该Future会在指定的时间后返回一个字符串：
struct DelayedString {
    duration: Duration,
    start_time: Option<Instant>,
}

impl Future for DelayedString {
    type Output = String;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if let Some(start_time) = self.start_time {
            if start_time.elapsed() >= self.duration {
                Poll::Ready(String::from("Hello, World!"))
            } else {
                self.start_time = Some(start_time);
                cx.waker().wake_by_ref();
                Poll::Pending
            }
        } else {
            self.start_time = Some(Instant::now());
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

async fn print_delayed_string(delay: Duration) {
    let delayed_string = DelayedString { duration: delay, start_time: None };
    println!("{}", delayed_string.await);
}
#[test]
fn future_test() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        print_delayed_string(Duration::from_secs(1)).await;
    });
}


