//! tsrs-only: which top-level statements the type of another one can depend on, for files that import each other.
//!
//! The compiler finds the edges (`statementgraph.rs` in `tsrs_compiler`). See notes/perf-type-only-evaluation.md.
//!
//! In an import circle an argument can lead back to the declaration that it is part of, or to a loop in the file that is
//! being checked, and then it matters when it is evaluated. Most arguments do not. The graph has a node for each
//! top-level statement of such a file, with an edge to each statement that a name in it can mean. An edge too many only
//! means that an argument is evaluated as in Go. One too few can lose or add an error.

use crate::*;

pub struct StatementGraph {
    files: FxHashMap<P<SourceFile>, GraphFile>,
    /// The functions with a written return type where a name outside of the body means something in it.
    with_seen_body: FxHashSet<P<Node>>,
    /// By node: the nodes it has edges to.
    edges: Vec<Vec<u32>>,
    /// The nodes from here on stand for the initializers with a written type in each statement. Only the control flow of
    /// the same file asks for their types, and that of another one for the key in `object[key]`.
    initializers: u32,
    /// By node: whether it can lead back to itself.
    on_cycle: Vec<bool>,
    /// By node: its strongly connected component.
    component: Vec<u32>,
    /// By component: the number of the set of files with a loop that it can lead to. Most components share one with others.
    loops: Vec<u32>,
    /// By set: `words` words with a bit for each file. The first set is empty.
    loop_sets: Vec<u64>,
    words: usize,
    /// By component: the end of the last file outside of its import circle that it can lead to (`Edges::outside`).
    outside: Vec<u32>,
}

/// What a node refers to.
#[derive(Clone, Default)]
pub struct Edges {
    pub nodes: Vec<u32>,
    /// One more than the position in the program of the last file with code outside of the import circle, or 0.
    pub outside: u32,
}

/// A file whose statements are nodes of the graph, or that is one node as a whole.
pub struct GraphFile {
    /// The node of its first statement, or of the file.
    pub first: u32,
    /// Declaration files, and there are many of them: nothing in them is evaluated.
    pub is_one_node: bool,
    /// The number of its import circle.
    pub circle: u32,
    /// Its position in the program.
    pub position: u32,
    /// The nodes of the statements with a loop whose variables have types that another statement can ask for.
    pub loops: Vec<u32>,
    /// The file's bit in `StatementGraph::loops`, if it has any.
    loop_bit: Option<u32>,
}

impl GraphFile {
    pub fn new(first: u32, circle: u32, position: u32, loops: Vec<u32>) -> Self {
        Self { first, is_one_node: false, circle, position, loops, loop_bit: None }
    }

    pub fn one_node(node: u32, circle: u32, position: u32) -> Self {
        Self { is_one_node: true, ..Self::new(node, circle, position, Vec::new()) }
    }
}

/// Whether `node` is a function with a control flow of its own. That of one that is called where it is written is part of
/// the control flow around it.
pub fn is_function_with_own_flow(node: P<Node>) -> bool {
    ast::is_function_like(Some(node))
        && ast::get_immediately_invoked_function_expression(node).is_none()
}

/// The body of `node` if it is a function with a written return type: no question from outside leads into it. (That of a
/// constructor, where such a type is an error, can have the types of properties.)
pub fn get_typed_body(node: P<Node>) -> Option<P<Node>> {
    let is_typed = is_function_with_own_flow(node)
        && node.type_node().is_some()
        && !ast::is_constructor_declaration(node);
    if is_typed { node.body() } else { None }
}

/// The initializer of `node` if it is a variable with a written type in a top-level statement. The types of the names in a
/// binding pattern can come from the initializer all the same.
pub fn get_typed_initializer(node: P<Node>) -> Option<P<Node>> {
    if !ast::is_variable_declaration(node)
        || node.type_node().is_none()
        || !node.name().is_some_and(ast::is_identifier)
    {
        return None;
    }
    let file = std::iter::successors(node.parent(), |n| n.parent()).nth(2)?;
    node.initializer().filter(|_| file.kind() == Kind::SourceFile)
}

impl StatementGraph {
    /// `component` has the strongly connected component of each node, numbered after all that it has edges to.
    pub fn new(
        mut files: Vec<(P<SourceFile>, GraphFile)>,
        with_seen_body: FxHashSet<P<Node>>,
        edges: Vec<Edges>,
        initializers: u32,
        component: Vec<u32>,
    ) -> Self {
        let mut sizes = vec![0u32; component.iter().max().map_or(0, |&c| c as usize + 1)];
        for &c in &component {
            sizes[c as usize] += 1;
        }
        let on_cycle = (0..edges.len())
            .map(|n| sizes[component[n] as usize] > 1 || edges[n].nodes.contains(&(n as u32)))
            .collect();

        // The bits are numbered within each circle.
        let mut bits: FxHashMap<u32, u32> = FxHashMap::default();
        for (_, file) in files.iter_mut().filter(|(_, file)| !file.loops.is_empty()) {
            let next = bits.entry(file.circle).or_default();
            file.loop_bit = Some(*next);
            *next += 1;
        }
        let words = bits.values().max().map_or(0, |&n| n as usize).div_ceil(64);
        let mut own_loops = Vec::new();
        for (_, file) in &files {
            if let Some(bit) = file.loop_bit {
                own_loops.extend(file.loops.iter().map(|&n| (component[n as usize], bit)));
            }
        }
        own_loops.sort_unstable();
        own_loops.dedup();
        let mut own_loops = own_loops.into_iter().peekable();
        let mut sets = LoopSets::new(words);
        let mut loops = Vec::with_capacity(sizes.len());
        let mut outside = vec![0; sizes.len()];
        let mut by_component: Vec<u32> = (0..edges.len() as u32).collect();
        by_component.sort_by_key(|&n| component[n as usize]);
        for nodes in by_component.chunk_by(|&a, &b| component[a as usize] == component[b as usize])
        {
            let c = component[nodes[0] as usize];
            let mut behind = Vec::new();
            let mut last_outside = 0;
            for edges in nodes.iter().map(|&n| &edges[n as usize]) {
                last_outside = edges.outside.max(last_outside);
                for t in edges.nodes.iter().map(|&target| component[target as usize]) {
                    if t != c {
                        last_outside = outside[t as usize].max(last_outside);
                        behind.push(loops[t as usize]);
                    }
                }
            }
            outside[c as usize] = last_outside;
            let own =
                std::iter::from_fn(|| own_loops.next_if(|&(of, _)| of == c)).map(|(_, bit)| bit);
            loops.push(sets.get_union(behind, own));
        }
        Self {
            files: files.into_iter().collect(),
            with_seen_body,
            edges: edges.into_iter().map(|edges| edges.nodes).collect(),
            initializers,
            on_cycle,
            component,
            loops,
            loop_sets: sets.words_of_sets,
            words,
            outside,
        }
    }

    fn get_loop_set(&self, node: u32) -> &[u64] {
        let start = self.loops[self.component[node as usize] as usize] as usize * self.words;
        &self.loop_sets[start..start + self.words]
    }

    /// The node for `node`, a part of `file`, unless nothing outside of a function's body asks for it.
    pub(crate) fn get_node(&self, file: P<SourceFile>, node: P<Node>) -> Option<u32> {
        let &GraphFile { first, is_one_node, .. } = self.files.get(&file)?;
        if is_one_node {
            return Some(first);
        }
        let mut statement = node;
        let mut is_in_typed_initializer = false;
        while let Some(outer) = statement.parent().filter(|n| n.kind() != Kind::SourceFile) {
            if get_typed_body(outer) == Some(statement) && !self.with_seen_body.contains(&outer) {
                return None;
            }
            is_in_typed_initializer |= get_typed_initializer(outer) == Some(statement);
            statement = outer;
        }
        let statements = file.statements.nodes();
        let start = statement.pos().order_key();
        let at = statements.binary_search_by_key(&start, |s| s.pos().order_key()).ok()?;
        if statements[at] != statement {
            return None;
        }
        Some(if is_in_typed_initializer { self.initializers } else { 0 } + first + at as u32)
    }

    pub(crate) fn has_file(&self, file: P<SourceFile>) -> bool {
        self.files.contains_key(&file)
    }

    /// The number of `file`, within its import circle, if it has a loop whose variables have types that another statement
    /// can ask for.
    pub(crate) fn get_number_of_loop(&self, file: P<SourceFile>) -> Option<usize> {
        self.files.get(&file)?.loop_bit.map(|bit| bit as usize)
    }

    /// The numbers of the files with a loop that `node` can lead to.
    pub(crate) fn get_loops(&self, node: u32) -> impl Iterator<Item = usize> {
        self.get_loop_set(node).iter().enumerate().flat_map(|(at, &bits)| {
            std::iter::successors(Some(bits), |bits| Some(bits & bits.wrapping_sub(1)))
                .take_while(|&bits| bits != 0)
                .map(move |bits| at * 64 + bits.trailing_zeros() as usize)
        })
    }

    /// Whether `node` can lead to a loop in `file`, a file of its import circle.
    pub(crate) fn leads_to_loop_in(&self, node: u32, file: P<SourceFile>) -> bool {
        self.files.get(&file).is_none_or(|file| self.leads_to_loop(node, file))
    }

    fn leads_to_loop(&self, node: u32, file: &GraphFile) -> bool {
        file.loop_bit
            .is_some_and(|bit| self.get_loop_set(node)[bit as usize / 64] & (1 << (bit % 64)) != 0)
    }

    /// Whether what the statement of `node`, a part of `file`, refers to can lead to a loop in `other`, a file of its import
    /// circle. The types of the variables of a loop can depend on what is asked first.
    pub(crate) fn can_lead_to_loop(
        &self,
        file: P<SourceFile>,
        node: P<Node>,
        other: P<SourceFile>,
    ) -> bool {
        let Some(other) = self.files.get(&other) else {
            return true;
        };
        self.get_node(file, node).is_none_or(|n| self.leads_to_loop(n, other))
    }

    /// The files that come before `file` in the program and import each other with it, and that are the first ones to ask
    /// for one of `declarations` in `file` if they are checked in order.
    pub(crate) fn get_files_asking_first(
        &self,
        file: P<SourceFile>,
        declarations: impl Iterator<Item = P<Node>>,
    ) -> Vec<P<SourceFile>> {
        let Some(&GraphFile { circle, position, .. }) = self.files.get(&file) else {
            return Vec::new();
        };
        let mut wanted: Vec<u32> = declarations.filter_map(|d| self.get_node(file, d)).collect();
        let mut before: Vec<_> = (self.files.iter())
            .filter(|(_, f)| f.circle == circle && f.position < position && !f.is_one_node)
            .collect();
        before.sort_unstable_by_key(|(_, f)| f.position);
        let mut reached = Reached::default();
        let mut asking = Vec::new();
        for (&other, &GraphFile { first, .. }) in before {
            if wanted.is_empty() {
                break;
            }
            for n in first..first + other.statements.nodes().len() as u32 {
                reached.add(n);
                reached.add(self.initializers + n);
            }
            let count = wanted.len();
            wanted.retain(|&n| !reached.has(self, n));
            if wanted.len() < count {
                asking.push(other);
            }
        }
        asking
    }

    /// What the check of `file` asks for, in the order of its statements.
    pub(crate) fn get_questions_of(&self, file: P<SourceFile>) -> Option<Questions<'_>> {
        let count = file.statements.nodes().len() as u32;
        self.files.get(&file).map(|file| Questions {
            graph: self,
            file,
            asked_by: FxHashMap::default(),
            followed: FxHashSet::default(),
            pending: Vec::new(),
            next: file.first,
            end: file.first + count,
            first_loops: FxHashMap::default(),
        })
    }

    /// Whether what the statement of `node`, a part of `file`, refers to can lead back to it.
    pub(crate) fn is_circular(&self, file: P<SourceFile>, node: P<Node>) -> bool {
        self.get_node(file, node).is_some_and(|n| self.on_cycle[n as usize])
    }

    /// Whether `node`, a part of `file`, can lead to a loop in `asking`, another file of its import circle, or to a file
    /// outside of the circle that comes after `asking`. That is one that `asking` refers to only through a file after it.
    pub(crate) fn can_lead_to(
        &self,
        file: P<SourceFile>,
        node: P<Node>,
        asking: P<SourceFile>,
    ) -> bool {
        let Some(asking) = self.files.get(&asking) else {
            return true;
        };
        self.get_node(file, node).is_none_or(|n| {
            self.leads_to_loop(n, asking)
                || self.outside[self.component[n as usize] as usize] > asking.position
        })
    }
}

/// Different sets of bits, each `words` words long.
struct LoopSets {
    words: usize,
    words_of_sets: Vec<u64>,
    numbers: FxHashMap<Box<[u64]>, u32>,
}

impl LoopSets {
    fn new(words: usize) -> Self {
        let empty = vec![0; words];
        Self {
            words,
            numbers: FxHashMap::from_iter([(empty.clone().into(), 0)]),
            words_of_sets: empty,
        }
    }

    /// The number of the set with everything in the sets `numbers` and with the bits `own`.
    fn get_union(&mut self, mut numbers: Vec<u32>, own: impl Iterator<Item = u32>) -> u32 {
        numbers.sort_unstable();
        numbers.dedup();
        let mut own = own.peekable();
        if own.peek().is_none()
            && let [] | [_] | [0, _] = numbers[..]
        {
            return numbers.last().copied().unwrap_or(0);
        }
        let mut union = vec![0; self.words].into_boxed_slice();
        for number in numbers {
            let start = number as usize * self.words;
            for (word, other) in union.iter_mut().zip(&self.words_of_sets[start..]) {
                *word |= other;
            }
        }
        for bit in own {
            union[bit as usize / 64] |= 1 << (bit % 64);
        }
        if let Some(&number) = self.numbers.get(&union) {
            return number;
        }
        let number = self.numbers.len() as u32;
        self.words_of_sets.extend(&union);
        self.numbers.insert(union, number);
        number
    }
}

/// The nodes that some nodes lead to.
#[derive(Default)]
pub struct Reached {
    nodes: FxHashSet<u32>,
    /// Those whose edges have not been followed yet.
    pending: Vec<u32>,
}

impl Reached {
    pub(crate) fn add(&mut self, n: u32) {
        if self.nodes.insert(n) {
            self.pending.push(n);
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Whether they lead to `n`.
    pub(crate) fn has(&mut self, graph: &StatementGraph, n: u32) -> bool {
        while let Some(from) = self.pending.pop() {
            for &target in &graph.edges[from as usize] {
                self.add(target);
            }
        }
        self.nodes.contains(&n)
    }
}

/// What the check of a file asks for, and when, as far as it leads to a loop in the file (`StatementGraph::get_questions_of`).
pub struct Questions<'a> {
    graph: &'a StatementGraph,
    file: &'a GraphFile,
    /// By component: the first statement of the file that leads to it.
    asked_by: FxHashMap<u32, u32>,
    followed: FxHashSet<u32>,
    /// What the statement before `next` leads to and has not been followed yet.
    pending: Vec<u32>,
    next: u32,
    end: u32,
    /// By component: the first loop of the file that it leads to.
    first_loops: FxHashMap<u32, Option<u32>>,
}

impl Questions<'_> {
    /// Whether the check asks for `node` before it comes to the first loop in the file that `node` can lead to.
    pub(crate) fn come_before_loop(&mut self, node: u32) -> bool {
        let component = self.graph.component[node as usize];
        // It leads to each loop in its own component.
        let (mut first, mut end) = (u32::MAX, u32::MAX);
        for &at in &self.file.loops {
            first = first.min(at);
            if self.graph.component[at as usize] == component {
                end = end.min(at);
            }
        }
        let Some(asking) = self.get_first_asking(component, end) else {
            return false;
        };
        asking < first
            || self.get_first_loop(node, component).is_some_and(|first_loop| asking < first_loop)
    }

    /// The first statement before `end` that leads to `component`.
    fn get_first_asking(&mut self, component: u32, end: u32) -> Option<u32> {
        loop {
            if let Some(&statement) = self.asked_by.get(&component) {
                return Some(statement).filter(|&statement| statement < end);
            }
            if let Some(from) = self.pending.pop() {
                for &to in &self.graph.edges[from as usize] {
                    self.follow(to);
                }
            } else if self.next < self.end.min(end) {
                self.next += 1;
                self.follow(self.next - 1);
                self.follow(self.graph.initializers + self.next - 1);
            } else {
                return None;
            }
        }
    }

    fn follow(&mut self, node: u32) {
        if self.graph.leads_to_loop(node, self.file) && self.followed.insert(node) {
            self.asked_by.entry(self.graph.component[node as usize]).or_insert(self.next - 1);
            self.pending.push(node);
        }
    }

    fn get_first_loop(&mut self, node: u32, component: u32) -> Option<u32> {
        if let Some(&known) = self.first_loops.get(&component) {
            return known;
        }
        let mut first: Option<u32> = None;
        let mut seen = FxHashSet::from_iter([node]);
        let mut pending = vec![node];
        while let Some(from) = pending.pop() {
            if self.file.loops.contains(&from) {
                first = first.into_iter().chain([from]).min();
            }
            for &to in &self.graph.edges[from as usize] {
                if self.graph.leads_to_loop(to, self.file) && seen.insert(to) {
                    pending.push(to);
                }
            }
        }
        self.first_loops.insert(component, first);
        first
    }
}

/// The files that some files lead to: those that they import, directly or not, and those that are visible without an
/// import.
#[derive(Default)]
pub struct ReachedFiles {
    files: FxHashSet<P<SourceFile>>,
    /// Those whose imports have not been followed yet.
    pending: Vec<P<SourceFile>>,
    /// The first files of import circles that lead to files outside of them.
    circles: FxHashSet<P<SourceFile>>,
    pending_circles: Vec<P<SourceFile>>,
}

impl ReachedFiles {
    pub(crate) fn is_empty(&self) -> bool {
        self.files.is_empty() && self.circles.is_empty()
    }

    pub(crate) fn add(&mut self, file: P<SourceFile>) {
        if self.files.insert(file) {
            self.pending.push(file);
        }
    }

    /// Adds the files outside of an import circle that it leads to. `circle` is its first file.
    pub(crate) fn add_all_behind(&mut self, circle: P<SourceFile>) {
        if self.circles.insert(circle) {
            self.pending_circles.push(circle);
        }
    }

    pub(crate) fn has(&mut self, program: &dyn Program, file: P<SourceFile>) -> bool {
        while let Some(circle) = self.pending_circles.pop() {
            let mut inside = vec![circle];
            let mut seen = FxHashSet::from_iter([circle]);
            let mut targets = program.files_visible_without_import();
            while let Some(from) = inside.pop() {
                targets.append(&mut program.imported_files(from));
                for target in std::mem::take(&mut targets) {
                    if program.import_circle(target) != circle {
                        self.add(target);
                    } else if seen.insert(target) {
                        inside.push(target);
                    }
                }
            }
        }
        if !self.pending.is_empty() {
            for target in program.files_visible_without_import() {
                self.add(target);
            }
        }
        while let Some(from) = self.pending.pop() {
            for target in program.imported_files(from) {
                self.add(target);
            }
        }
        self.files.contains(&file)
    }
}
