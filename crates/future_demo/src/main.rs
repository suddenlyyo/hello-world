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
///在 Rust 中，Future 是异步编程的核心概念之一。它代表了一个尚未完成的异步操作，并提供了一种方便的方式来等待操作的完成和获取结果
/// 如果要进行异步编程，需要添加一些异步运行时和库依赖项到项目的 Cargo.toml 文件中。例如，可以添加 tokio 运行时和 reqwest 库来进行异步网络请求。
/// 定义一个实现 Future trait 的结构体，该结构体表示一个异步操作。在结构体中实现 poll() 方法来检查异步操作是否已经完成。如果没有完成，则返回 Poll::Pending，否则返回 Poll::Ready(result)，其中 result 是异步操作的结果。
///```
///use std::future::Future;
///use std::pin::Pin;
///use std::task::{Context, Poll};
///
/// struct MyFuture {
///     result: Option<i32>,
/// }
///
/// impl Future for MyFuture {
///     type Output = i32;
///
///     fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
///         if let Some(result) = self.result {
///             Poll::Ready(result)
///         } else {
///             // 异步操作没有完成，返回Pending
///             self.result = Some(42); // 假设异步操作完成了
///             cx.waker().wake_by_ref(); // 通知调度器继续轮询
///             Poll::Pending
///         }
///     }
/// }
///  //运行代码：可以使用 tokio 运行时来运行 Future。例如，可以定义一个 main() 函数，并在其中调用异步函数
/// #[tokio::main]
/// async fn main() -> Result<(), Box<dyn std::error::Error>> {
///
///     let future = MyFuture { result: None };
///     let result = future.await;
///     println!("{}", result);
///     Ok(())
/// }
///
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
    let delayed_string = DelayedString {
        duration: delay,
        start_time: None,
    };
    println!("{}", delayed_string.await);
}

#[test]
fn future_test() {
    tokio::runtime::Runtime::new().unwrap().block_on(async {
        print_delayed_string(Duration::from_secs(1)).await;
    });
}

//在Rust中，type Output = String;是将Future trait的关联类型Output指定为String类型。
// 这意味着该Future实现了一个异步计算，并最终产生了一个String类型的结果。
//具体来说，Future trait的Output类型表示异步计算的结果类型。
// 在创建自定义的Future时，需要指定一个具体的类型作为Output类型，并在poll方法中返回这个类型的值或者表示未完成状态的Poll::Pending枚举值。
//例如，在以下代码片段中，我们创建了一个返回数字1的Future：
struct MyFuture;

impl Future for MyFuture {
    type Output = i32;
    #[allow(dead_code, unused_variables)]
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Poll::Ready(1)
    }
}
//在上面的代码中，MyFuture实现了Future trait，
// 并将其Output类型指定为i32。在poll方法中，我们直接返回Poll::Ready(1)，表示异步计算已经完成并产生了一个值为1的结果。


mod sync_call_async;

fn main() {}