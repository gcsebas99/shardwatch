//! Small generic helpers.

use std::collections::BTreeMap;

use crate::detect::Alert;

/// The `n` items with the largest `key`, largest first. Items with equal keys keep their
/// original relative order. Returns references into `items`, no clones.
///
/// `top_n_by(&players, 3, |p| p.gold)`
pub fn top_n_by<T, K, F>(items: &[T], n: usize, key: F) -> Vec<&T>
where
    K: Ord,
    F: Fn(&T) -> K,
{
    let _ = (items, n, key);
    todo!()
}

/// Group alerts by player. Within a player, alerts keep their input order.
pub fn alerts_by_player(alerts: &[Alert]) -> BTreeMap<&str, Vec<&Alert>> {
    let _ = alerts;
    todo!()
}
