//! async fn in trait（AFIT）示例
//!
//! Rust 1.75（2023 年 12 月）稳定了两大 trait 相关特性：
//!
//! | 特性 | 全称 | 说明 |
//! |------|------|------|
//! | AFIT | Async Fn In Trait | trait 中直接声明 `async fn` 方法 |
//! | RPITIT | Return Position Impl Trait In Trait | trait 方法返回 `impl Trait` |
//!
//! ## 演进历史
//!
//! | 时期 | 写法 | 问题 |
//! |------|------|------|
//! | 1.75 之前 | `#[async_trait]` 宏（第三方库） | 宏把 async fn 脱糖为 `Pin<Box<dyn Future>>`，有堆分配开销 |
//! | 1.75 之前 | 手动 `fn fetch(&self) -> impl Future<Output = ...>` | 写法繁琐，且不能用于 dyn Trait |
//! | 1.75+ | 原生 `async fn` in trait | 零开销，编译器自动脱糖为 RPITIT |
//!
//! ## 限制
//!
//! - 含 `async fn` 的 trait 默认**不是 dyn 兼容**（object safe）的，
//!   因为返回的 future 大小在编译期未知，无法放入 trait 对象的 vtable
//! - 需要 `dyn` 时仍使用 `#[async_trait]` 宏或 `trait-variant` 库
//! - 公共库 trait 中的 `async fn` 无法显式加 `Send` 约束（会产生
//!   `async_fn_in_trait` 警告）；需要跨线程时手写
//!   `fn fetch(&self) -> impl Future<Output = T> + Send` 形式

// 本模块为教学示例，单线程 block_on 执行，无需 Send 约束
#![allow(async_fn_in_trait)]

/// 原生 AFIT：直接在 trait 中声明 async fn（Rust 1.75+）
///
/// 编译器会自动将其脱糖为：
/// `fn fetch(&self) -> impl Future<Output = String> + Send`（RPITIT 形式）
pub trait AsyncFetcher {
    /// 异步获取数据
    async fn fetch(&self, key: &str) -> String;

    /// async fn 也支持默认实现
    async fn fetch_with_prefix(&self, key: &str, prefix: &str) -> String {
        let data = self.fetch(key).await;
        format!("{prefix}{data}")
    }
}

/// 手写 RPITIT：AFIT 的"展开形式"，展示编译器背后做了什么
///
/// 与上面的 `async fn fetch` 完全等价，但显式写出了返回的 Future 类型
pub trait ManualAsyncFetcher {
    /// 返回位置 impl Trait：具体 Future 类型由实现者决定，调用方无需知道
    fn fetch(&self, key: &str) -> impl Future<Output = String>;
}

use std::future::Future;

/// 模拟远程数据源：用 AFIT 实现 AsyncFetcher
pub struct RemoteDb {
    pub latency_ms: u64,
}

impl AsyncFetcher for RemoteDb {
    async fn fetch(&self, key: &str) -> String {
        // 真实场景这里是网络 I/O；用立即返回模拟
        format!("来自 RemoteDb 的 {key}")
    }
}

/// 模拟缓存数据源：同样实现 AsyncFetcher
pub struct LocalCache;

impl AsyncFetcher for LocalCache {
    async fn fetch(&self, key: &str) -> String {
        format!("来自 LocalCache 的 {key}")
    }
}

/// 用手写 RPITIT 实现 ManualAsyncFetcher
///
/// 展示返回位置 impl Trait 的灵活性：返回的具体类型可以是任意 Future
impl ManualAsyncFetcher for LocalCache {
    fn fetch(&self, key: &str) -> impl Future<Output = String> {
        // async 块本身就是返回位置 impl Trait 的一种形式
        async move { format!("手动 Future: {key}") }
    }
}

/// 泛型函数接受任意 AsyncFetcher 实现：AFIT 与泛型完美配合
///
/// 这是 AFIT 的核心使用场景 —— 静态分发，零开销
pub async fn run_query<F: AsyncFetcher>(fetcher: &F, key: &str) -> String {
    fetcher.fetch_with_prefix(key, "[结果] ").await
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::executor::block_on;

    #[test]
    fn test_afit_implementation() {
        let db = RemoteDb { latency_ms: 10 };
        // block_on 在同步测试中执行 async 方法
        let result = block_on(db.fetch("user:1"));
        assert_eq!(result, "来自 RemoteDb 的 user:1");
    }

    #[test]
    fn test_afit_default_method() {
        let cache = LocalCache;
        // 默认实现的 async 方法同样可用
        let result = block_on(cache.fetch_with_prefix("user:2", "[缓存] "));
        assert_eq!(result, "[缓存] 来自 LocalCache 的 user:2");
    }

    #[test]
    fn test_afit_generic_dispatch() {
        // 泛型静态分发：编译期为每个具体类型生成专用代码
        let db_result = block_on(run_query(&RemoteDb { latency_ms: 5 }, "order:9"));
        assert_eq!(db_result, "[结果] 来自 RemoteDb 的 order:9");

        let cache_result = block_on(run_query(&LocalCache, "order:9"));
        assert_eq!(cache_result, "[结果] 来自 LocalCache 的 order:9");
    }

    #[test]
    fn test_manual_rpitit() {
        let cache = LocalCache;
        // LocalCache 同时实现了两个 trait 且都有 fetch，需显式消歧义
        let future = ManualAsyncFetcher::fetch(&cache, "manual:1");
        let result = block_on(future);
        assert_eq!(result, "手动 Future: manual:1");
    }

    // 以下代码无法编译：AFIT trait 默认不是 dyn 兼容的
    // 注释保留作为知识点对照：
    //
    // let fetchers: Vec<&dyn AsyncFetcher> = vec![&db, &cache]; // 编译错误！
    //
    // 解决方案（三选一）：
    // 1. 使用 #[async_trait] 宏（转为 Pin<Box<dyn Future>>，有分配开销）
    // 2. 使用 trait-variant 库生成 dyn 兼容版本
    // 3. 泛型 + 枚举代替 trait 对象
}
