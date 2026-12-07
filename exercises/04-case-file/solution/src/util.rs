//! Known-good `util` module from exercise 03.


use std::collections::BTreeMap;

use crate::detect::Alert;

pub fn top_n_by<T, K, F>(items: &[T], n: usize, key: F) -> Vec<&T>
where
    K: Ord,
    F: Fn(&T) -> K,
{
    let mut refs: Vec<&T> = items.iter().collect();
    refs.sort_by_key(|item| std::cmp::Reverse(key(item)));
    refs.truncate(n);
    refs
}

pub fn alerts_by_player(alerts: &[Alert]) -> BTreeMap<&str, Vec<&Alert>> {
    let mut map: BTreeMap<&str, Vec<&Alert>> = BTreeMap::new();
    for a in alerts {
        map.entry(a.player.as_str()).or_default().push(a);
    }
    map
}
