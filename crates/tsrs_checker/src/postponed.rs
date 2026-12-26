//! tsrs-only: what was left out for the type of a declaration (typeonly.rs, sharedresults.rs) and matters after all when
//! the same checker comes to a file of the same import circle (notes/perf-type-only-evaluation.md).

use crate::statementgraph::StatementGraph;
use crate::typeonly::LeaveOut;
use crate::*;

/// What was left out in the files of an import circle.
#[derive(Default)]
pub struct Postponed {
    /// In the order in which it was put off, in which Go has evaluated it. `None` once it is evaluated.
    entries: Vec<Option<Entry>>,
    /// By file: the positions of what is in it.
    by_file: FxHashMap<P<SourceFile>, Vec<usize>>,
    /// The number of entries that have been looked up in the statement graph.
    linked: usize,
    /// By number of a file with a loop (`StatementGraph::get_loops`): how many of them are in other files and can lead to
    /// the loop.
    leading_to: Vec<u32>,
    /// How many of them are not in the graph.
    leading_anywhere: u32,
}

#[derive(Clone, Copy)]
struct Entry {
    node: P<Node>,
    file: P<SourceFile>,
    /// The file whose check asked for it.
    asking: Option<P<SourceFile>>,
    /// Its node in the statement graph.
    statement: Option<u32>,
}

impl Postponed {
    fn add(&mut self, node: P<Node>, file: P<SourceFile>, asking: Option<P<SourceFile>>) {
        self.by_file.entry(file).or_default().push(self.entries.len());
        self.entries.push(Some(Entry { node, file, asking, statement: None }));
    }

    fn take(&mut self, at: usize, graph: Option<&StatementGraph>) -> Option<Entry> {
        let entry = self.entries[at].take()?;
        if let Some(graph) = graph.filter(|_| at < self.linked) {
            self.for_each_count(graph, &entry, |count| *count -= 1);
        }
        Some(entry)
    }

    fn for_each_count(&mut self, graph: &StatementGraph, entry: &Entry, f: impl Fn(&mut u32)) {
        let Some(statement) = entry.statement else {
            f(&mut self.leading_anywhere);
            return;
        };
        let own = graph.get_number_of_loop(entry.file);
        for number in graph.get_loops(statement).filter(|&number| own != Some(number)) {
            if self.leading_to.len() <= number {
                self.leading_to.resize(number + 1, 0);
            }
            f(&mut self.leading_to[number]);
        }
    }

    /// Whether one of them, in another file, can lead to the loop with `number`.
    fn has_any_leading_to(&self, number: Option<usize>) -> bool {
        self.leading_anywhere > 0
            || number.and_then(|number| self.leading_to.get(number)).is_some_and(|&n| n > 0)
    }
}

impl Checker {
    /// Notes that `node` in `file` has not been evaluated in full, for the case that this checker checks a file of the same
    /// import circle later: a call whose arguments were left out, or a declaration whose type came from another checker
    /// (sharedresults.rs).
    pub(crate) fn check_later(&mut self, file: P<SourceFile>, node: P<Node>) {
        if self.source_file_links.get(file).type_checked.get() {
            return;
        }
        let circle = self.program.import_circle(file);
        if self.checking_file.is_some_and(|other| self.program.import_circle(other) == circle) {
            self.note_left_out_inside(file, node);
        } else {
            self.left_out.files.add(file);
        }
        self.note_left_out(file);
        let asking = self.checking_file;
        self.left_out.postponed.entry(circle).or_default().add(node, file, asking);
    }

    /// Notes that `node` in `file` is left out for a file of the same import circle. Returns its node in the statement graph.
    fn note_left_out_inside(&mut self, file: P<SourceFile>, node: P<Node>) -> Option<u32> {
        self.left_out.files.add_all_behind(self.program.import_circle(file));
        let graph = self.program.statement_graph()?;
        let statement = graph.get_node(file, node)?;
        self.left_out.inside.add(statement);
        Some(statement)
    }

    /// Before the check of `file`: evaluates what was left out in it, and what was left out in other files of its import
    /// circle and leads to a loop in it. What only a file asked for that comes after this one, Go asks for after this check.
    /// If that is in `file` itself and leads to a loop in it, the check evaluates it in its place.
    pub(crate) fn check_postponed(&mut self, file: P<SourceFile>) {
        let circle = self.program.import_circle(file);
        let Some(mut postponed) = self.left_out.postponed.remove(&circle) else {
            return;
        };
        let mut due = postponed.by_file.remove(&file).unwrap_or_default();
        let mut entries: Vec<(usize, Entry)> = Vec::new();
        let has_others = !postponed.by_file.is_empty();
        let graph = if has_others { self.program.statement_graph() } else { None };
        let mut take = |postponed: &mut Postponed, due: Vec<usize>| {
            entries.extend(due.into_iter().filter_map(|at| Some((at, postponed.take(at, graph)?))));
        };
        take(&mut postponed, std::mem::take(&mut due));
        if has_others {
            due = self.get_due_in_other_files(&mut postponed, file, graph);
            take(&mut postponed, due);
            self.left_out.postponed.insert(circle, postponed);
        }
        entries.sort_unstable_by_key(|&(at, _)| at);

        let mut now = Vec::new();
        let mut seen = FxHashSet::default();
        for (_, Entry { node, file: other, asking, .. }) in entries {
            if !seen.insert(node) {
                continue;
            }
            let is_in_place = other == file
                && asking.is_some_and(|asking| self.is_checked_before(file, asking))
                && self
                    .program
                    .statement_graph_of(file)
                    .is_none_or(|graph| graph.can_lead_to_loop(file, node, file));
            if is_in_place {
                self.check_in_place(node);
            } else {
                now.push(node);
            }
        }
        let save_current_node = self.current_node;
        for node in now {
            self.current_node = Some(node);
            self.instantiation_count = 0;
            match node.kind() {
                Kind::CallExpression | Kind::NewExpression => {
                    self.signature_links.get(node).resolved_signature.set(None);
                    self.check_expression(node);
                }
                Kind::VariableDeclaration => {
                    self.check_declaration_initializer(node, CheckMode::Normal, None);
                }
                _ => {
                    self.get_return_type_from_body(node, CheckMode::Normal);
                }
            }
        }
        self.current_node = save_current_node;
    }

    /// The positions of what is in other files and cannot wait until these are checked.
    fn get_due_in_other_files(
        &mut self,
        postponed: &mut Postponed,
        file: P<SourceFile>,
        graph: Option<&StatementGraph>,
    ) -> Vec<usize> {
        if let Some(graph) = graph {
            // What a file outside of the circle asked for counts from now on as left out inside.
            for at in std::mem::replace(&mut postponed.linked, postponed.entries.len())
                ..postponed.entries.len()
            {
                if let Some(mut entry) = postponed.entries[at] {
                    entry.statement = self.note_left_out_inside(entry.file, entry.node);
                    postponed.entries[at] = Some(entry);
                    postponed.for_each_count(graph, &entry, |count| *count += 1);
                }
            }
        }
        // Without it, or if this checker leaves out less, nothing can wait.
        let graph = graph
            .filter(|graph| self.left_out.allowed == LeaveOut::Everywhere && graph.has_file(file));
        if graph.is_some_and(|g| !postponed.has_any_leading_to(g.get_number_of_loop(file))) {
            return Vec::new();
        }
        let mut questions = graph.and_then(|graph| graph.get_questions_of(file));
        let mut is_due = |entry: &Entry| {
            if entry.file == file {
                return false;
            }
            let (Some(graph), Some(statement)) = (graph, entry.statement) else {
                return !entry.asking.is_some_and(|asking| self.is_checked_before(file, asking));
            };
            graph.leads_to_loop_in(statement, file)
                && (!entry.asking.is_some_and(|asking| self.is_checked_before(file, asking))
                    || questions.as_mut().is_some_and(|q| q.come_before_loop(statement)))
        };
        let entries = postponed.entries.iter().enumerate();
        entries
            .filter_map(|(at, entry)| entry.as_ref().is_some_and(&mut is_due).then_some(at))
            .collect()
    }

    /// Forgets the types of the expressions around `node`, a call whose arguments were left out, so that the check of its
    /// function or statement comes to it.
    fn check_in_place(&mut self, node: P<Node>) {
        if !matches!(node.kind(), Kind::CallExpression | Kind::NewExpression) {
            return; // a declaration whose type came from another checker
        }
        let is_whole =
            |node: &P<Node>| ast::is_function_like(Some(*node)) || ast::is_statement(*node);
        for outer in std::iter::successors(Some(node), |n| n.parent()).take_while(|n| !is_whole(n))
        {
            if ast::is_call_like_expression(outer) {
                self.signature_links.get(outer).resolved_signature.set(None);
            }
            self.type_node_links.get(outer).resolved_type.set(None);
        }
        self.left_out.in_place.push(node);
    }

    /// At the end of the check of a file: evaluates the calls that it has not come to (`check_in_place`). Returns whether
    /// there were any.
    pub(crate) fn check_rest_in_place(&mut self) -> bool {
        let mut nodes = std::mem::take(&mut self.left_out.in_place);
        nodes.retain(|&node| self.signature_links.get(node).resolved_signature.get().is_none());
        let save_current_node = self.current_node;
        for &node in &nodes {
            self.current_node = Some(node);
            self.instantiation_count = 0;
            self.check_expression(node);
        }
        self.current_node = save_current_node;
        !nodes.is_empty()
    }
}
