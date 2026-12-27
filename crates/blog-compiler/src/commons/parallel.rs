//! CPU・ネットワーク処理を上限付きのスレッドで並列実行する汎用ヘルパー。

use std::thread;

/// 過剰な並列化を避けるための既定ワーカー数。
pub(crate) const DEFAULT_MAX_WORKERS: usize = 8;

/// 入力をバケットへ分割し、各バケットを別スレッドで処理して結果をバケット順に返す。
///
/// 分割しない場合はカレントスレッドで一度だけ処理する。ワーカーのパニックは呼び出し元へ伝播する。
pub(crate) fn map_buckets<T, R, F>(items: Vec<T>, max_workers: usize, f: F) -> Vec<R>
where
    T: Send,
    R: Send,
    F: Fn(Vec<T>) -> R + Sync,
{
    if items.is_empty() {
        return Vec::new();
    }

    let worker_count = worker_count(items.len(), max_workers);
    if worker_count <= 1 {
        return vec![f(items)];
    }

    let buckets = split_into_buckets(items, worker_count);
    thread::scope(|scope| {
        buckets
            .into_iter()
            .map(|bucket| {
                let f = &f;
                scope.spawn(move || f(bucket))
            })
            .collect::<Vec<_>>()
            .into_iter()
            .map(|handle| handle.join().expect("並列処理ワーカーがパニックしました"))
            .collect()
    })
}

fn worker_count(item_count: usize, max_workers: usize) -> usize {
    let available = thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(1);

    available.min(max_workers).min(item_count).max(1)
}

fn split_into_buckets<T>(items: Vec<T>, bucket_count: usize) -> Vec<Vec<T>> {
    let mut buckets = (0..bucket_count)
        .map(|_| Vec::new())
        .collect::<Vec<Vec<T>>>();
    for (index, item) in items.into_iter().enumerate() {
        buckets[index % bucket_count].push(item);
    }

    buckets
}
