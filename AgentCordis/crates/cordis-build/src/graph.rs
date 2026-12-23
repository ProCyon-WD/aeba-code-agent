use super::{
    PlanError,
    model::{Source, valid_name},
};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fmt::Write,
};

struct Edge {
    target: Option<usize>,
    service: String,
    realm: String,
    offset: usize,
}

pub(super) struct Graph {
    // Display labels are escaped; node identity is its index.
    names: Vec<String>,
    edges: Vec<Vec<Edge>>,
}

impl Graph {
    pub fn build(source: &Source) -> Result<Self, PlanError> {
        let plan = &source.plan;
        let mut errors = Vec::new();
        if plan.version != 1 {
            errors.push(format!(
                "{}: unsupported plan version {}; expected 1",
                source.path, plan.version
            ));
        }
        for (name, ty) in &plan.contracts {
            if !valid_name(name) || syn::parse_str::<syn::TypePath>(ty.get_ref()).is_err() {
                errors.push(format!(
                    "{}: invalid contract name or Rust type path: {name:?}",
                    source.location(ty.span().start)
                ));
            }
        }
        let mut ids = BTreeMap::new();
        for plugin in &plan.plugins {
            if !valid_name(plugin.id.get_ref()) {
                errors.push(format!(
                    "{}: invalid plugin id",
                    source.location(plugin.id.span().start)
                ));
            }
            if let Some(previous) = ids.get(plugin.id.get_ref()) {
                errors.push(format!(
                    "{}: duplicate plugin id {:?}; first at {}",
                    source.location(plugin.id.span().start),
                    plugin.id.get_ref(),
                    source.location(*previous)
                ));
            } else {
                ids.insert(plugin.id.get_ref(), plugin.id.span().start);
            }
            if let Some(condition) = &plugin.when
                && !plan.conditions.contains_key(condition.get_ref())
            {
                errors.push(format!(
                    "{}: unknown condition {:?}",
                    source.location(condition.span().start),
                    condition.get_ref()
                ));
            }
            // Duplicate positions obscure whether the dependency is optional.
            let mut dependencies = BTreeSet::new();
            for dep in &plugin.requires {
                if !dependencies.insert((dep.service.get_ref(), &dep.realm)) {
                    errors.push(format!(
                        "{}: duplicate dependency {:?} in {}",
                        source.location(dep.service.span().start),
                        dep.service.get_ref(),
                        plugin.id.get_ref().escape_debug()
                    ));
                }
            }
        }
        let mut plugins: Vec<_> = plan.plugins.iter().filter(|p| source.active(p)).collect();
        plugins.sort_by_key(|p| p.id.get_ref());
        let mut graph = Self {
            names: plugins
                .iter()
                .map(|p| p.id.get_ref().escape_debug().to_string())
                .collect(),
            edges: (0..plugins.len()).map(|_| Vec::new()).collect(),
        };
        // A value of None is an explicitly declared external provider.
        let mut providers = BTreeMap::new();
        let mut ambiguous = BTreeSet::new();
        let mut declarations: Vec<_> = std::iter::once((None, &plan.external))
            .chain(
                plugins
                    .iter()
                    .enumerate()
                    .map(|(id, p)| (Some(id), &p.provides)),
            )
            .flat_map(|(provider, services)| {
                services.iter().map(move |service| (provider, service))
            })
            .collect();
        declarations.sort_by_key(|(_, service)| service.service.span().start);
        for (provider, service) in declarations {
            validate_service(
                source,
                service.service.get_ref(),
                &service.realm,
                service.service.span().start,
                &mut errors,
            );
            let key = (service.service.get_ref().clone(), service.realm.clone());
            if let Some((_, previous)) = providers.get(&key) {
                errors.push(format!(
                    "{}: ambiguous provider for {}@{}; first at {}",
                    source.location(service.service.span().start),
                    key.0.escape_debug(),
                    key.1.escape_debug(),
                    source.location(*previous)
                ));
                ambiguous.insert(key);
            } else {
                providers.insert(key, (provider, service.service.span().start));
            }
        }
        for (id, plugin) in plugins.iter().enumerate() {
            for dep in &plugin.requires {
                validate_service(
                    source,
                    dep.service.get_ref(),
                    &dep.realm,
                    dep.service.span().start,
                    &mut errors,
                );
                let key = (dep.service.get_ref().clone(), dep.realm.clone());
                if dep.optional || ambiguous.contains(&key) {
                    continue;
                }
                if let Some((target, _)) = providers.get(&key) {
                    graph.edges[id].push(Edge {
                        target: *target,
                        service: key.0.escape_debug().to_string(),
                        realm: key.1.escape_debug().to_string(),
                        offset: dep.service.span().start,
                    });
                } else {
                    errors.push(format!("{}: missing provider for {}@{} required by {} (declare external services explicitly)", source.location(dep.service.span().start), key.0.escape_debug(), key.1.escape_debug(), graph.names[id]));
                }
            }
            graph.edges[id].sort_by(|a, b| {
                (&a.target, &a.service, &a.realm).cmp(&(&b.target, &b.service, &b.realm))
            });
        }
        for component in graph.components() {
            if component.len() == 1
                && !graph.edges[component[0]]
                    .iter()
                    .any(|e| e.target == Some(component[0]))
            {
                continue;
            }
            let members = component
                .iter()
                .map(|id| graph.names[*id].as_str())
                .collect::<Vec<_>>()
                .join(", ");
            let witness = graph.witness(&component);
            let mut message = format!(
                "dependency cycle [{members}]: {}",
                graph.names[component[0]]
            );
            for (id, edge) in witness {
                write!(
                    message,
                    " --[{}@{} at {}]--> {}",
                    edge.service,
                    edge.realm,
                    source.location(edge.offset),
                    graph.names[id]
                )
                .unwrap();
            }
            errors.push(message);
        }
        if !errors.is_empty() {
            return Err(PlanError::new(format!(
                "{}\n{}",
                graph.render(source),
                errors.join("\n")
            )));
        }
        Ok(graph)
    }

    // Iterative Kosaraju: no recursion limit for large plugin assemblies.
    fn components(&self) -> Vec<Vec<usize>> {
        let mut visited = vec![false; self.names.len()];
        let mut order = Vec::new();
        let mut reverse = vec![Vec::new(); self.names.len()];
        for (id, edges) in self.edges.iter().enumerate() {
            for target in edges.iter().filter_map(|e| e.target) {
                reverse[target].push(id);
            }
        }
        for root in 0..self.names.len() {
            let mut stack = vec![(root, false)];
            while let Some((id, exiting)) = stack.pop() {
                if exiting {
                    order.push(id);
                    continue;
                }
                if visited[id] {
                    continue;
                }
                visited[id] = true;
                stack.push((id, true));
                for target in self.edges[id].iter().rev().filter_map(|e| e.target) {
                    if !visited[target] {
                        stack.push((target, false));
                    }
                }
            }
        }
        visited.fill(false);
        let mut components = Vec::new();
        for root in order.into_iter().rev() {
            if visited[root] {
                continue;
            }
            let mut stack = vec![root];
            let mut component = Vec::new();
            visited[root] = true;
            while let Some(id) = stack.pop() {
                component.push(id);
                for target in &reverse[id] {
                    if !visited[*target] {
                        visited[*target] = true;
                        stack.push(*target);
                    }
                }
            }
            component.sort_unstable();
            components.push(component);
        }
        components.sort_by_key(|component| component[0]);
        components
    }

    fn witness(&self, component: &[usize]) -> Vec<(usize, &Edge)> {
        let members: BTreeSet<_> = component.iter().copied().collect();
        let root = component[0];
        let first = self.edges[root]
            .iter()
            .find(|e| e.target.is_some_and(|id| members.contains(&id)))
            .unwrap();
        let start = first.target.unwrap();
        let mut queue = VecDeque::from([start]);
        let mut previous = BTreeMap::from([(start, None)]);
        while let Some(id) = queue.pop_front() {
            if id == root {
                break;
            }
            for edge in &self.edges[id] {
                if let Some(target) = edge.target
                    && members.contains(&target)
                    && !previous.contains_key(&target)
                {
                    previous.insert(target, Some((id, edge)));
                    queue.push_back(target);
                }
            }
        }
        let mut path = Vec::new();
        let mut id = root;
        while id != start {
            let (parent, edge) = previous[&id].unwrap();
            path.push((id, edge));
            id = parent;
        }
        path.push((start, first));
        path.reverse();
        path
    }

    pub fn render(&self, source: &Source) -> String {
        let mut output = format!(
            "Cordis startup dependencies: {} (consumer -> provider; required only)\n",
            source.path
        );
        let mut visited = vec![false; self.names.len()];
        let mut active = vec![false; self.names.len()];
        let mut incoming = vec![false; self.names.len()];
        for target in self.edges.iter().flatten().filter_map(|edge| edge.target) {
            incoming[target] = true;
        }
        let roots = (0..self.names.len()).filter(|id| !incoming[*id]);
        for root in roots.chain(0..self.names.len()) {
            if visited[root] {
                continue;
            }
            // Keep indentation bounded; deep graphs remain finite and readable.
            let mut stack = vec![(root, 0usize, None, false)];
            while let Some((id, depth, incoming, exiting)) = stack.pop() {
                if exiting {
                    active[id] = false;
                    continue;
                }
                let prefix = depth_prefix(depth);
                let label = incoming
                    .map(|edge: &Edge| {
                        format!(
                            " --[{}@{} at {}]",
                            edge.service,
                            edge.realm,
                            source.location(edge.offset)
                        )
                    })
                    .unwrap_or_default();
                let mark = if active[id] {
                    " [cycle]"
                } else if visited[id] {
                    " [already expanded]"
                } else {
                    ""
                };
                writeln!(output, "{prefix}{}{label}{mark}", self.names[id]).unwrap();
                if visited[id] {
                    continue;
                }
                visited[id] = true;
                active[id] = true;
                stack.push((id, depth, None, true));
                for edge in self.edges[id].iter().rev() {
                    if let Some(target) = edge.target {
                        stack.push((target, depth + 1, Some(edge), false));
                    } else {
                        let prefix = depth_prefix(depth + 1);
                        writeln!(
                            output,
                            "{prefix}external --[{}@{} at {}]",
                            edge.service,
                            edge.realm,
                            source.location(edge.offset)
                        )
                        .unwrap();
                    }
                }
            }
        }
        output
    }
}

fn depth_prefix(depth: usize) -> String {
    let indent = "  ".repeat(depth.min(20));
    if depth > 20 {
        format!("{indent}[depth {depth}] ")
    } else {
        indent
    }
}

fn validate_service(
    source: &Source,
    name: &str,
    realm: &str,
    offset: usize,
    errors: &mut Vec<String>,
) {
    if !valid_name(name) || !valid_name(realm) || !source.plan.contracts.contains_key(name) {
        errors.push(format!(
            "{}: unknown contract or invalid service/realm {name:?}@{realm:?}",
            source.location(offset)
        ));
    }
}
