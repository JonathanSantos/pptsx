//! O mesmo trabalho em vários itens, com um teto de threads: uma por slide levava um deck de 100 slides a quase
//! 800 MB, porque todas as imagens ficavam na memória ao mesmo tempo.

use std::sync::atomic::{AtomicUsize, Ordering};

/// Quantas threads a máquina roda de fato; 1 quando o sistema não diz.
pub fn cores() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from)
}

/// `f` em cada item, em até `workers` threads, com os resultados na ordem dos itens.
pub fn map<T: Sync, R: Send>(items: &[T], workers: usize, f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let work = || {
        let take = || {
            let i = next.fetch_add(1, Ordering::Relaxed);
            items.get(i).map(|item| (i, item))
        };
        std::iter::from_fn(take).map(|(i, item)| (i, f(item))).collect::<Vec<(usize, R)>>()
    };
    let mut done: Vec<(usize, R)> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers.min(items.len())).map(|_| scope.spawn(work)).collect();
        handles.into_iter().flat_map(|h| h.join().expect("thread de trabalho")).collect()
    });
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, r)| r).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_keep_the_order_of_the_items() {
        let items: Vec<usize> = (0..50).collect();
        assert_eq!(map(&items, 4, |n| n * 2), items.iter().map(|n| n * 2).collect::<Vec<_>>());
        assert!(map(&[] as &[usize], 4, |n| *n).is_empty());
    }

    #[test]
    fn never_runs_more_items_at_once_than_workers() {
        let (running, peak) = (AtomicUsize::new(0), AtomicUsize::new(0));
        map(&[(); 30], 3, |()| {
            peak.fetch_max(running.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(1));
            running.fetch_sub(1, Ordering::SeqCst);
        });
        assert!((1..=3).contains(&peak.load(Ordering::SeqCst)));
    }
}
