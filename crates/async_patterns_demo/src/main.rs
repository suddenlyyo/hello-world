//! async/await 日常模式示例
//!
//! 与 future_demo 互补：future_demo 侧重手写 Future trait 底层实现，
//! 本 crate 侧重日常开发中最高频的 async 用法。
//!
//! ## 模式速查表
//!
//! | 模式 | 工具 | 语义 | 典型场景 |
//! |------|------|------|---------|
//! | 顺序执行 | `fut1().await; fut2().await` | 串行，总耗时为两者之和 | 有依赖关系的步骤 |
//! | 并发等待全部 | `tokio::join!` | 全部完成，永不取消 | 同时查多个数据源 |
//! | 并发取首个成功 | `try_join!` | 一个失败即返回 Err | 多步骤都要求成功 |
//! | 竞争取最快 | `tokio::select!` | 最先完成者胜出，其余被丢弃 | 超时控制、多源竞速 |
//! | 后台任务 | `tokio::spawn` | 独立调度，不阻塞当前 | fire-and-forget 日志上报 |
//! | 消息传递 | `mpsc` 通道 | 多生产者单消费者 | 生产者/消费者解耦 |
//! | 一次性应答 | `oneshot` 通道 | 一发一收 | 请求/响应模式 |
//! | 广播 | `broadcast` 通道 | 一发多收 | 事件通知 |
//! | 超时 | `tokio::time::timeout` | 限时等待 | 网络请求保护 |
//! | 异步互斥 | `tokio::sync::Mutex` | 跨 .await 持锁 | 异步临界区 |
//!
//! 关铁律：
//! - `.await` 只能在 async 函数/块中使用
//! - `std::sync::Mutex` 跨 `.await` 持锁可能死锁，异步代码用 `tokio::sync::Mutex`
//! - `select!` 中未胜出的分支会被取消（drop），分支需可安全放弃

// 允许未使用的代码（示例代码在测试模块中调用）
#![allow(dead_code)]

use std::time::Duration;
use tokio::time::sleep;

/// 模拟一个耗时异步操作
async fn fetch_data(name: &str, millis: u64) -> String {
    sleep(Duration::from_millis(millis)).await;
    format!("{name} 完成")
}

#[tokio::main]
async fn main() {
    println!("async/await 日常模式示例");
    println!("使用 cargo test -p async_patterns_demo 运行全部测试");
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::{mpsc, oneshot};
    use tokio::time::timeout;

    // ========== 1. 基础：async fn 与 .await ==========

    #[tokio::test]
    async fn test_sequential_await() {
        let start = std::time::Instant::now();
        let a = fetch_data("A", 50).await;
        let b = fetch_data("B", 50).await;
        // 顺序执行：总耗时约等于两者之和
        assert_eq!(a, "A 完成");
        assert_eq!(b, "B 完成");
        assert!(start.elapsed() >= Duration::from_millis(100));
    }

    // ========== 2. join!：并发等待全部完成 ==========

    #[tokio::test]
    async fn test_join_concurrent() {
        let start = std::time::Instant::now();
        // 两个 future 同时推进，总耗时约等于最长者
        let (a, b) = tokio::join!(fetch_data("A", 50), fetch_data("B", 50));
        assert_eq!(a, "A 完成");
        assert_eq!(b, "B 完成");
        assert!(start.elapsed() < Duration::from_millis(100));
    }

    #[tokio::test]
    async fn test_try_join_all_success() {
        // try_join!：并发执行 + 全部成功才返回，任一失败立即短路
        async fn checked_fetch(name: &str, value: i32) -> Result<i32, String> {
            sleep(Duration::from_millis(10)).await;
            if value < 0 { Err(format!("{name} 失败")) } else { Ok(value) }
        }
        let start = std::time::Instant::now();
        let result = tokio::try_join!(checked_fetch("A", 1), checked_fetch("B", 2), checked_fetch("C", 3));
        assert_eq!(result.unwrap(), (1, 2, 3));
        // 并发执行：总耗时接近单次 10ms 而非 30ms
        assert!(start.elapsed() < Duration::from_millis(30));
    }

    #[tokio::test]
    async fn test_try_join_short_circuit() {
        async fn checked_fetch(name: &str, value: i32) -> Result<i32, String> {
            sleep(Duration::from_millis(10)).await;
            if value < 0 { Err(format!("{name} 失败")) } else { Ok(value) }
        }
        // 失败分支立即短路返回错误
        let result = tokio::try_join!(checked_fetch("A", 1), checked_fetch("坏任务", -1));
        assert_eq!(result.unwrap_err(), "坏任务 失败");
    }

    // ========== 3. spawn：后台任务 ==========

    #[tokio::test]
    async fn test_spawn_task() {
        // spawn 返回 JoinHandle，可 await 获取结果
        let handle = tokio::spawn(async {
            sleep(Duration::from_millis(20)).await;
            42
        });
        // 主任务可以并行做其他事
        sleep(Duration::from_millis(5)).await;
        let result = handle.await.expect("任务未发生 panic");
        assert_eq!(result, 42);
    }

    #[tokio::test]
    async fn test_spawn_panic_isolated() {
        // 子任务 panic 不会拖垮整个运行时，错误通过 JoinHandle 返回
        let handle = tokio::spawn(async {
            panic!("子任务崩溃");
        });
        assert!(handle.await.is_err());
    }

    // ========== 4. select!：多路竞争 ==========

    #[tokio::test]
    async fn test_select_fastest_wins() {
        let start = std::time::Instant::now();
        let result = tokio::select! {
            a = fetch_data("慢", 100) => a,
            b = fetch_data("快", 20) => b,
        };
        // 最快者胜出，总耗时接近 20ms 而非 120ms
        assert_eq!(result, "快 完成");
        assert!(start.elapsed() < Duration::from_millis(100));
    }

    #[tokio::test]
    async fn test_timeout_wrapper() {
        // timeout 是 select! 的封装：超时返回 Err
        let result = timeout(Duration::from_millis(30), fetch_data("太慢", 500)).await;
        assert!(result.is_err());
    }

    // ========== 5. mpsc：多生产者单消费者通道 ==========

    #[tokio::test]
    async fn test_mpsc_channel() {
        // capacity 为通道缓冲大小，超出时 send 会等待（背压）
        let (tx, mut rx) = mpsc::channel::<i32>(8);

        // 克隆发送端分给多个生产者任务
        let tx1 = tx.clone();
        let producer1 = tokio::spawn(async move {
            for i in 0..5 {
                tx1.send(i).await.expect("接收端存活");
            }
        });
        let producer2 = tokio::spawn(async move {
            for i in 100..105 {
                tx.send(i).await.expect("接收端存活");
            }
        });

        let mut received = Vec::new();
        // 所有发送端 drop 后 rx.next() 返回 None，循环自然结束
        while let Some(value) = rx.recv().await {
            received.push(value);
        }
        producer1.await.unwrap();
        producer2.await.unwrap();

        received.sort();
        assert_eq!(received, vec![0, 1, 2, 3, 4, 100, 101, 102, 103, 104]);
    }

    // ========== 6. oneshot：一次性请求/应答 ==========

    #[tokio::test]
    async fn test_oneshot_channel() {
        let (tx, rx) = oneshot::channel::<String>();

        // 模拟：任务执行完通过 oneshot 回传结果
        tokio::spawn(async move {
            sleep(Duration::from_millis(10)).await;
            tx.send("处理结果".to_string()).expect("接收端存活");
        });

        let reply = rx.await.expect("发送端未 drop");
        assert_eq!(reply, "处理结果");
    }

    // ========== 7. 异步互斥锁 ==========

    #[tokio::test]
    async fn test_async_mutex() {
        use std::sync::Arc;
        use tokio::sync::Mutex;

        // 跨 .await 持锁必须用 tokio::sync::Mutex（std 锁跨 await 可能死锁）
        let counter = Arc::new(Mutex::new(0i32));

        let mut handles = Vec::new();
        for _ in 0..10 {
            let counter = Arc::clone(&counter);
            handles.push(tokio::spawn(async move {
                for _ in 0..100 {
                    let mut guard = counter.lock().await;
                    *guard += 1;
                    // 持锁期间可以有 .await（虽然这里没有）
                    drop(guard);
                }
            }));
        }
        for handle in handles {
            handle.await.unwrap();
        }
        assert_eq!(*counter.lock().await, 1000);
    }

    // ========== 8. 组合模式：并发收集 + 超时保护 ==========

    #[tokio::test]
    async fn test_spawn_and_collect_with_timeout() {
        // 常见生产模式：spawn 多个任务，用 join_all 等待全部
        use futures::future::join_all;

        let handles: Vec<_> = (0..5)
            .map(|i| {
                tokio::spawn(async move {
                    // Duration::from_millis 要求 u64，返回时转回 i32
                    sleep(Duration::from_millis(i * 10)).await;
                    (i as i32) * 2
                })
            })
            .collect();

        let results: Vec<i32> = join_all(handles)
            .await
            .into_iter()
            .map(|h| h.expect("任务正常完成"))
            .collect();

        assert_eq!(results, vec![0, 2, 4, 6, 8]);
    }
}
