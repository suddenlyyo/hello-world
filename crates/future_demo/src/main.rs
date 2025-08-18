// 允许未使用的代码和未使用的变量警告（编译时忽略这些警告）
#![allow(dead_code, unused_variables)]

// 引入标准库中的Future trait和其他相关类型
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::{Duration, Instant};

/// 延迟结构体，用于演示 Future 的实现
struct Delay {
    /// 延迟结束的时间点（使用Instant表示）
    when: Instant,
}

/// 为Delay类型实现Future trait，使其可以异步等待
impl Future for Delay {
    // 设置Future执行完成后返回的类型为静态字符串引用
    type Output = &'static str;

    // 实现poll方法，这是Future的核心方法
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        // 获取可变引用（因为self是Pin包装的，需要使用get_mut方法）
        let this = self.get_mut();

        // 检查当前时间是否已经达到或超过设定的延迟时间
        if Instant::now() >= this.when {
            println!("Delay completed"); // 延迟完成
            Poll::Ready("done") // 返回Ready状态和结果
        } else {
            // 如果延迟未完成，需要设置唤醒机制

            // 克隆唤醒器(waker)，用于后续唤醒任务
            let waker = cx.waker().clone();
            // 获取延迟结束时间
            let when = this.when;

            // 创建一个新线程来模拟定时器
            std::thread::spawn(move || {
                // 获取当前时间
                let now = Instant::now();

                // 如果当前时间还没到设定的延迟时间
                if now < when {
                    // 线程睡眠直到延迟时间到达
                    std::thread::sleep(when - now);
                }

                // 延迟时间到达后，调用waker的wake方法唤醒任务
                waker.wake();
            });

            // 返回Pending状态，表示Future还未完成
            Poll::Pending
        }
    }
}

// 使用tokio的main宏来运行异步main函数
#[tokio::main]
async fn main() {
    // 创建一个Delay实例，设置2秒后完成
    let delay = Delay { when: Instant::now() + Duration::from_secs(2) };

    println!("Waiting for delay..."); // 打印等待信息

    // 使用await等待Delay Future完成，并获取结果
    let result = delay.await;

    // 打印Future返回的结果
    println!("Result: {result}");
    // 打印完成信息
    println!("Delay finished");
}

// 引入stream_demo模块（但代码中未展示该模块内容）
mod stream_demo;
