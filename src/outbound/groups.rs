use super::{MAX_GROUP_DEPTH, ProxyGroupConfig};
use std::collections::HashMap;

/// Iterative post-order DFS. Count group hops, reserving the final lookup for the leaf.
pub(super) fn diagnostics(groups: &[ProxyGroupConfig]) -> Vec<String> {
    let index: HashMap<_, _> = groups
        .iter()
        .enumerate()
        .map(|(i, g)| (g.name.as_str(), i))
        .collect();
    let mut active = vec![None; groups.len()];
    let mut depth = vec![0usize; groups.len()];
    let mut warnings = Vec::new();
    let mut stack = Vec::new();
    for root in 0..groups.len() {
        if depth[root] != 0 {
            continue;
        }
        stack.push((root, 0usize));
        active[root] = Some(0usize);
        while let Some(&(i, next)) = stack.last() {
            if let Some(name) = groups[i].proxies.get(next) {
                stack.last_mut().unwrap().1 += 1;
                let Some(&child) = index.get(name.as_str()) else {
                    continue;
                };
                if let Some(pos) = active[child] {
                    let path = stack[pos..]
                        .iter()
                        .map(|&(n, _)| groups[n].name.as_str())
                        .chain(std::iter::once(name.as_str()))
                        .collect::<Vec<_>>()
                        .join(" -> ");
                    warnings.push(format!(
                        "proxy-group `{name}` participates in a cycle: {path}"
                    ));
                } else if depth[child] == 0 {
                    active[child] = Some(stack.len());
                    stack.push((child, 0));
                }
            } else {
                stack.pop();
                active[i] = None;
                depth[i] = 1 + groups[i]
                    .proxies
                    .iter()
                    .filter_map(|n| index.get(n.as_str()))
                    .map(|&child| depth[child])
                    .max()
                    .unwrap_or(0);
            }
        }
    }
    for (group, levels) in groups.iter().zip(depth) {
        if levels >= MAX_GROUP_DEPTH {
            warnings.push(format!(
                "proxy-group `{}` nesting exceeds {MAX_GROUP_DEPTH} levels including leaf",
                group.name
            ));
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edge(name: &str, target: &str) -> ProxyGroupConfig {
        serde_yaml::from_str(&format!("name: {name}\ntype: select\nproxies: [{target}]")).unwrap()
    }

    #[test]
    fn reports_cycle_and_self_reference_once() {
        for (groups, path) in [
            (vec![edge("A", "B"), edge("B", "A")], "A -> B -> A"),
            (vec![edge("A", "A")], "A -> A"),
        ] {
            let diagnostics = diagnostics(&groups);
            assert_eq!(diagnostics.len(), 1);
            assert!(diagnostics[0].ends_with(path));
        }
    }

    #[test]
    fn group_depth_reserves_leaf_lookup() {
        for n in [15, 16, 17, 200] {
            let groups: Vec<_> = (0..n)
                .map(|i| {
                    let target = if i + 1 == n {
                        "DIRECT".to_owned()
                    } else {
                        format!("C{}", i + 1)
                    };
                    edge(&format!("C{i}"), &target)
                })
                .collect();
            let warnings = diagnostics(&groups);
            assert_eq!(warnings.is_empty(), n < MAX_GROUP_DEPTH);
            if n >= MAX_GROUP_DEPTH {
                assert!(warnings[0].contains("`C0` nesting exceeds 16"));
            }
        }
    }
}
