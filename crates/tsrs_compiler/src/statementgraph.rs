//! tsrs-only: finds the edges of the graph of the statements in files that import each other (`statementgraph.rs` in
//! `tsrs_checker`).

use rayon::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet};
use tsrs_ast::{
    self as ast, INTERNAL_SYMBOL_NAME_MODULE_EXPORTS, Kind, ModifierFlags, NodeFlags, SourceFile,
    Symbol, SymbolFlags,
};
use tsrs_checker::statementgraph::{
    Edges, GraphFile, StatementGraph, get_typed_body, get_typed_initializer,
    is_function_with_own_flow,
};
use tsrs_core::{ModuleKind, P};

use crate::checkerpool::components;
use crate::program::{Program, worker_pool};

type Node = P<ast::Node>;

/// For files of an import circle with more files everything in it is evaluated as in Go.
const MAX_FILES: usize = 6000;

/// A name with more declarations than this in its file has a node of its own, for the references to it.
const MANY_DECLARATIONS: usize = 16;

/// What a reference means is not followed through more modules that export it again: it can be anything in the next one.
const MANY_EXPORTS: usize = 64;

/// In the number of a module: it is not in the graph, but has code, and the rest of the number is its position in the
/// program.
const OUTSIDE: u32 = 1 << 31;

/// The first node of each kind. The statements of all files start at 0.
#[derive(Clone, Copy)]
struct Layout {
    /// One for the exports of each module: what uses the module as a value. A declaration file has no other node.
    modules: u32,
    /// One for the control flow of each file outside of functions, where a condition can narrow a variable for what
    /// follows. Every statement of the file leads there, and it leads to what any of them can refer to without a name.
    flows: u32,
    /// One for what each import circle declares in the global scope or adds to other modules.
    globals: u32,
    /// One for each statement: the initializers with a written type in it. Only the control flow of the same file asks
    /// for their types, and that of another one if they are keys (`KEY`).
    initializers: u32,
    /// One for each name with many declarations.
    names: u32,
}

/// The files with a place in the graph of the import circles, and the first file of the circle of each: those that are in
/// a circle with others, which has code and is not too large.
fn get_files_in_circles(program: &Program) -> FxHashMap<P<SourceFile>, P<SourceFile>> {
    let first_of = program.import_circles();
    let mut circles: FxHashMap<P<SourceFile>, (usize, bool)> = FxHashMap::default();
    #[expect(clippy::iter_over_hash_type, reason = "counts, so the order does not matter")]
    for (file, first) in first_of {
        let (size, has_code) = circles.entry(*first).or_default();
        *size += 1;
        *has_code |= !file.is_declaration_file.get();
    }
    let is_in_graph = |first: &P<SourceFile>| matches!(circles[first], (..=MAX_FILES, true));
    first_of.iter().filter(|(_, first)| is_in_graph(first)).map(|(&f, &first)| (f, first)).collect()
}

fn make_graph_of_circles(program: &Program) -> StatementGraph {
    let first_of = get_files_in_circles(program);
    let mut numbers: FxHashMap<P<SourceFile>, u32> = FxHashMap::default();
    let mut files = Vec::new();
    let mut circle_of = Vec::new();
    let mut positions = Vec::new();
    let mut indices: FxHashMap<P<SourceFile>, u32> = FxHashMap::default();
    for (position, &file) in program.files.iter().enumerate() {
        if let Some(first) = first_of.get(&file) {
            let next = numbers.len() as u32;
            indices.insert(file, files.len() as u32);
            files.push(file);
            circle_of.push(*numbers.entry(*first).or_insert(next));
            positions.push(position as u32);
        } else if !file.is_declaration_file.get() && !ast::is_json_source_file(file) {
            indices.insert(file, OUTSIDE | position as u32);
        }
    }
    // A thread of the pool that waits for the others could start a checker, which would wait for this graph.
    let is_parallel = !program.single_threaded() && rayon::current_thread_index().is_none();
    make_graph(program, &files, &circle_of, &positions, &indices, is_parallel)
}

/// `circle_of` has the number of the import circle of each of `files`, `positions` its position in the program.
fn make_graph(
    program: &Program,
    files: &[P<SourceFile>],
    circle_of: &[u32],
    positions: &[u32],
    indices: &FxHashMap<P<SourceFile>, u32>,
    is_parallel: bool,
) -> StatementGraph {
    let summarize = |&file: &P<SourceFile>| Summary::new(program, file, indices);
    let mut summaries: Vec<Summary> = if is_parallel {
        worker_pool().install(|| files.par_iter().map(summarize).collect())
    } else {
        files.iter().map(summarize).collect()
    };

    let mut first = Vec::with_capacity(files.len());
    let mut count = 0;
    let mut name_edges = Vec::new();
    for summary in &mut summaries {
        #[expect(clippy::iter_over_hash_type, reason = "only numbers the nodes")]
        for (&name, declarations) in &summary.declared {
            if declarations.len() > MANY_DECLARATIONS {
                summary.with_node.insert(name, name_edges.len() as u32);
                name_edges.push(declarations.iter().map(|(at, _)| count + at).collect::<Vec<_>>());
            }
        }
        first.push(count);
        count += summary.statements.len() as u32;
    }
    let modules = count;
    let flows = modules + files.len() as u32;
    let globals = flows + files.len() as u32;
    let initializers = globals + circle_of.iter().max().map_or(0, |&circle| circle + 1);
    let names = initializers + count;
    let layout = Layout { modules, flows, globals, initializers, names };
    let linker = Linker::new(&summaries, &first, circle_of, positions, layout);
    let link = |file: usize| linker.get_edges(file);
    let linked: Vec<Vec<[Edges; 2]>> = if is_parallel {
        worker_pool().install(|| (0..files.len()).into_par_iter().map(link).collect())
    } else {
        (0..files.len()).map(link).collect()
    };
    let mut edges = vec![Edges::default(); names as usize];
    edges.extend(name_edges.into_iter().map(|mut nodes| {
        nodes.extend_from_within(..);
        let in_initializers = nodes.len() / 2;
        nodes[in_initializers..].iter_mut().for_each(|n| *n += initializers);
        Edges { nodes, outside: 0 }
    }));
    for at in 0..files.len() {
        edges[flows as usize + at] = linker.get_edges_to(circle_of[at], &summaries[at].implicit);
    }
    for (file, statements) in linked.into_iter().enumerate() {
        for (at, [targets, in_initializers]) in statements.into_iter().enumerate() {
            let node = first[file] + at as u32;
            let summary = &summaries[file].statements[at];
            edges[node as usize] = targets;
            edges[(initializers + node) as usize] = in_initializers;
            edges[modules as usize + file].nodes.push(node);
            if summaries[file].is_opaque {
                edges[modules as usize + file].nodes.push(initializers + node);
            }
            if summary.is_in_flow {
                edges[flows as usize + file].nodes.push(node);
            }
            if summary.is_global {
                edges[(globals + circle_of[file]) as usize].nodes.push(node);
            }
        }
    }

    for (at, _) in files.iter().enumerate().filter(|(_, f)| f.is_declaration_file.get()) {
        let module = modules + at as u32;
        edges[module as usize].nodes = linker.get_edges_to_file(at);
        edges[(globals + circle_of[at]) as usize].nodes.push(module);
    }

    let component = components(edges.len(), |v, k| edges[v].nodes.get(k).map(|&t| t as usize));
    let with_seen_body = summaries.iter().flat_map(|s| s.with_seen_body.iter().copied()).collect();
    let graph_files = files
        .iter()
        .enumerate()
        .map(|(at, &file)| {
            if file.is_declaration_file.get() {
                let module = modules + at as u32;
                return (file, GraphFile::one_node(module, circle_of[at], positions[at]));
            }
            let statements = summaries[at].statements.iter().enumerate();
            let loops = statements.filter(|(_, s)| s.has_loop).map(|(s, _)| first[at] + s as u32);
            (file, GraphFile::new(first[at], circle_of[at], positions[at], loops.collect()))
        })
        .collect();
    StatementGraph::new(graph_files, with_seen_body, edges, initializers, component)
}

/// What a name means: a statement, the exports of a module in the import circle, or something in the file at a position in
/// the program that is not in the circle. That does not lead back.
#[derive(Clone, Copy)]
enum Target {
    Statement(u32),
    /// The number of a name with many declarations.
    Name(u32),
    Module(u32),
    Outside(u32),
}

enum Import {
    Name(u32, &'static str),
    Module(u32),
}

/// The modules in the graph that the module specifiers in a file mean.
#[derive(Default)]
struct Specifiers {
    modules: FxHashMap<Node, u32>,
    /// Those that an ECMAScript module of Node.js has for a `CommonJS` one, whose default import is the module.
    of_common_js: FxHashSet<Node>,
}

impl Specifiers {
    fn get(&self, specifier: Option<Node>) -> Option<u32> {
        self.modules.get(&specifier?).copied()
    }

    fn get_export(&self, specifier: Option<Node>, name: &'static str) -> Vec<Import> {
        let mut imports = Vec::new();
        if let Some(module) = self.get(specifier) {
            imports.push(Import::Name(module, name));
            if name == "default" && specifier.is_some_and(|s| self.of_common_js.contains(&s)) {
                imports.push(Import::Module(module));
            }
        }
        imports
    }
}

/// What a name can be of, as bits: `type X = z.infer<typeof X>` next to `const X = ...` is no circle.
type Meaning = u8;
const VALUE: Meaning = 1;
const TYPE: Meaning = 2;
const NAMESPACE: Meaning = 4;
const ANY: Meaning = VALUE | TYPE | NAMESPACE;
/// The name is the key in `object[key]`, or another name for one (`export default key`). For what `key` is the control
/// flow asks for its initializer even if it has a written type.
const KEY: Meaning = 8;

/// A name as it is written: `a`, or `a.b.c` with what follows `a`.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Reference {
    names: Box<[&'static str]>,
    /// Of the first name.
    meaning: Meaning,
}

impl Reference {
    fn to_anything(name: &'static str) -> Self {
        Self { names: Box::new([name]), meaning: ANY }
    }
}

/// A statement that declares a name, and what it declares it as.
type Declaration = (u32, Meaning);

/// The statements among `declarations` that declare the name as something that `meaning` includes.
fn with_meaning(declarations: &[Declaration], meaning: Meaning) -> impl Iterator<Item = u32> {
    declarations.iter().filter(move |(_, declared)| declared & meaning != 0).map(|&(at, _)| at)
}

/// What one file declares and refers to. Statements are numbered within the file here.
#[derive(Default)]
struct Summary {
    declared: FxHashMap<&'static str, Vec<Declaration>>,
    /// The names with many declarations, by number.
    with_node: FxHashMap<&'static str, u32>,
    /// Those of them that are exported where they are declared.
    exported: FxHashSet<&'static str>,
    imports: FxHashMap<&'static str, Vec<Import>>,
    /// `export { a as b }` by `b`.
    exported_as: FxHashMap<&'static str, Vec<&'static str>>,
    /// `export { a as b } from "m"` and `export * as b from "m"` by `b`.
    reexports: FxHashMap<&'static str, Vec<Import>>,
    /// The names of exports that come from a module outside the graph.
    external: FxHashSet<&'static str>,
    /// The modules of `export * from "m"`.
    stars: Vec<u32>,
    statements: Vec<StatementSummary>,
    /// The modules that any statement can refer to without a name: that of the JSX runtime, and every module that the file
    /// imports if it is a declaration file or a JavaScript file, where a comment can have a type.
    implicit: Vec<u32>,
    /// Any export can be any statement: a declaration file, a JavaScript file, or one with `export =`.
    is_opaque: bool,
    /// See `StatementGraph`.
    with_seen_body: Vec<Node>,
}

/// What a statement refers to, except for what is in the body of a function with a written return type.
#[derive(Default)]
struct StatementSummary {
    names: Names,
    in_typed_initializers: Names,
    has_typed_initializer: bool,
    is_global: bool,
    is_in_flow: bool,
    /// A loop whose variables have types that another statement can ask for.
    has_loop: bool,
}

impl StatementSummary {
    /// Makes no difference between the initializers with a written type and the rest of the statement. What refers to `f`
    /// after `const x: T = (f.y = z)` or `const x: T = isT(f) ? f : z` asks for `z` and `isT`.
    fn add_typed_initializers(&mut self) {
        let Names { references, modules, has_inner_circle } =
            std::mem::take(&mut self.in_typed_initializers);
        self.names.references.extend(references);
        self.names.modules.extend(modules);
        self.names.has_inner_circle |= has_inner_circle;
    }
}

#[derive(Default)]
struct Names {
    references: Vec<Reference>,
    modules: Vec<u32>,
    /// Something in the statement can lead to itself without a name from the top level of the file: by `this` or `super`, or
    /// by a name that is declared inside the statement and used before the end of its declaration.
    has_inner_circle: bool,
}

/// Finds what the names in the summaries mean.
struct Linker<'a> {
    summaries: &'a [Summary],
    first: &'a [u32],
    circle_of: &'a [u32],
    positions: &'a [u32],
    layout: Layout,
    /// By name: the modules that export it, other than by `export *`.
    exporters: FxHashMap<&'static str, Vec<u32>>,
    /// By module: a bit for each module of its circle that its `export *` lead to; empty if it has none.
    behind_stars: Vec<Vec<u64>>,
    /// By module: those of them any of whose exports can be any statement.
    opaque_behind_stars: Vec<Vec<u32>>,
    /// By module: the position of the last module outside of its circle that they lead to.
    outside_stars: Vec<Option<u32>>,
}

impl<'a> Linker<'a> {
    fn new(
        summaries: &'a [Summary],
        first: &'a [u32],
        circle_of: &'a [u32],
        positions: &'a [u32],
        layout: Layout,
    ) -> Self {
        let words = summaries.len().div_ceil(64);
        let mut is_behind_star = vec![false; summaries.len()];
        let mut behind_stars = vec![Vec::new(); summaries.len()];
        let mut opaque_behind_stars = vec![Vec::new(); summaries.len()];
        let mut outside_stars = vec![None; summaries.len()];
        for (module, summary) in summaries.iter().enumerate() {
            if summary.stars.is_empty() {
                continue;
            }
            let mut bits = vec![0u64; words];
            let mut work = summary.stars.clone();
            while let Some(m) = work.pop() {
                if let Some(position) =
                    get_position_outside(circle_of[module], m, circle_of, positions)
                {
                    outside_stars[module] = outside_stars[module].max(Some(position));
                    continue;
                }
                let (word, bit) = (m as usize / 64, 1 << (m % 64));
                if bits[word] & bit == 0 {
                    bits[word] |= bit;
                    is_behind_star[m as usize] = true;
                    if summaries[m as usize].is_opaque {
                        opaque_behind_stars[module].push(m);
                    }
                    work.extend(&summaries[m as usize].stars);
                }
            }
            behind_stars[module] = bits;
        }
        let mut exporters: FxHashMap<&'static str, Vec<u32>> = FxHashMap::default();
        for (module, summary) in summaries.iter().enumerate().filter(|&(m, _)| is_behind_star[m]) {
            let mut names: Vec<&'static str> = summary
                .exported
                .iter()
                .chain(summary.exported_as.keys())
                .chain(summary.reexports.keys())
                .copied()
                .collect();
            names.sort_unstable();
            names.dedup();
            for name in names {
                exporters.entry(name).or_default().push(module as u32);
            }
        }
        Self {
            summaries,
            first,
            circle_of,
            positions,
            layout,
            exporters,
            behind_stars,
            opaque_behind_stars,
            outside_stars,
        }
    }

    fn get_position_outside(&self, circle: u32, module: u32) -> Option<u32> {
        get_position_outside(circle, module, self.circle_of, self.positions)
    }

    /// The edges of each statement of `file`, and those of its initializers with a written type.
    fn get_edges(&self, file: usize) -> Vec<[Edges; 2]> {
        let statements = self.summaries[file].statements.iter();
        statements
            .zip(self.first[file]..)
            .map(|(s, n)| {
                let mut edges = self.get_targets(file, &s.names);
                if s.names.has_inner_circle {
                    edges.nodes.push(n);
                }
                if !s.has_typed_initializer {
                    return [edges, Edges::default()];
                }
                // The written type is the contextual type of the initializer.
                let mut in_initializers = self.get_targets(file, &s.in_typed_initializers);
                in_initializers.nodes.push(n);
                if s.in_typed_initializers.has_inner_circle {
                    in_initializers.nodes.push(n + self.layout.initializers);
                }
                [edges, in_initializers]
            })
            .collect()
    }

    /// What everything in `file` leads to.
    fn get_edges_to_file(&self, file: usize) -> Vec<u32> {
        vec![self.layout.flows + file as u32, self.layout.globals + self.circle_of[file]]
    }

    fn get_edges_to(&self, circle: u32, modules: &[u32]) -> Edges {
        let mut edges = Edges::default();
        for &module in modules {
            match self.get_position_outside(circle, module) {
                Some(position) => edges.outside = edges.outside.max(position + 1),
                None => edges.nodes.push(self.layout.modules + module),
            }
        }
        edges
    }

    fn get_targets(&self, file: usize, names: &Names) -> Edges {
        let mut found = Vec::new();
        let mut keys = Vec::new();
        for reference in &names.references {
            let from = found.len();
            self.resolve(file, reference, &mut found);
            if reference.meaning & KEY != 0 {
                keys.extend_from_slice(&found[from..]);
            }
        }
        let Edges { mut nodes, mut outside } =
            self.get_edges_to(self.circle_of[file], &names.modules);
        nodes.extend(self.get_edges_to_file(file));
        nodes.extend(keys.into_iter().filter_map(|target| match target {
            Target::Statement(n) => Some(self.layout.initializers + n),
            _ => None,
        }));
        let own = self.first[file]..self.first[file] + self.summaries[file].statements.len() as u32;
        for target in found {
            match target {
                Target::Statement(n) => {
                    nodes.push(n);
                    if own.contains(&n) {
                        nodes.push(self.layout.initializers + n);
                    }
                }
                Target::Name(n) => nodes.push(self.layout.names + n),
                Target::Module(m) => nodes.push(self.layout.modules + m),
                Target::Outside(position) => outside = outside.max(position + 1),
            }
        }
        nodes.sort_unstable();
        nodes.dedup();
        Edges { nodes, outside }
    }

    fn resolve(&self, file: usize, reference: &Reference, found: &mut Vec<Target>) {
        let summary = &self.summaries[file];
        let Some((name, members)) = reference.names.split_first() else {
            return;
        };
        let meaning = reference.meaning;
        self.add_declarations(file, name, meaning, found);
        // `export { A } from "m"` can be merged with a declaration.
        let merged = summary.exported.get(name).and_then(|name| summary.reexports.get(name));
        for import in summary.imports.get(name).into_iter().chain(merged).flatten() {
            self.follow(self.circle_of[file], import, (meaning, members), found, &mut Vec::new());
        }
    }

    /// Adds the statements of `file` that declare `name`. Returns whether there are any, perhaps with another meaning.
    fn add_declarations(
        &self,
        file: usize,
        name: &'static str,
        meaning: Meaning,
        found: &mut Vec<Target>,
    ) -> bool {
        let summary = &self.summaries[file];
        if let Some(&node) = summary.with_node.get(name) {
            found.push(Target::Name(node));
            return true;
        }
        summary.declared.get(name).is_some_and(|declarations| {
            let statements = with_meaning(declarations, meaning);
            found.extend(statements.map(|s| Target::Statement(self.first[file] + s)));
            true
        })
    }

    /// Adds what `import`, as something with a meaning, followed by members means in `circle`.
    fn follow(
        &self,
        circle: u32,
        import: &Import,
        (meaning, members): (Meaning, &[&'static str]),
        found: &mut Vec<Target>,
        seen: &mut Vec<(u32, &'static str, usize)>,
    ) {
        let (module, name, path) = match (import, members) {
            (&Import::Name(module, name), _) => (module, name, (meaning, members)),
            (&Import::Module(module), [name, rest @ ..]) => {
                if *name == "default" && self.get_position_outside(circle, module).is_none() {
                    found.push(Target::Module(module)); // See `Specifiers::of_common_js`.
                }
                (module, *name, (ANY, rest))
            }
            (&Import::Module(module), []) => {
                let outside = self.get_position_outside(circle, module);
                found.push(outside.map_or(Target::Module(module), Target::Outside));
                return;
            }
        };
        if let Some(position) = self.get_position_outside(circle, module) {
            found.push(Target::Outside(position));
            return;
        }
        let mut is_found = self.follow_own_export(circle, module, name, path, found, seen);
        if !is_found {
            let behind = &self.behind_stars[module as usize];
            for &other in self.exporters.get(name).into_iter().flatten() {
                if behind.get(other as usize / 64).is_some_and(|w| w & (1 << (other % 64)) != 0) {
                    is_found |= self.follow_own_export(circle, other, name, path, found, seen);
                }
            }
            let opaque = &self.opaque_behind_stars[module as usize];
            found.extend(opaque.iter().map(|&m| Target::Module(m)));
        }
        if !is_found {
            let outside = self.outside_stars[module as usize].map(Target::Outside);
            // `import x from "m"` can be the module itself.
            if name == "default" || outside.is_none() {
                found.push(Target::Module(module));
            }
            found.extend(outside);
        }
    }

    /// Adds what the export `name` of `module` means if it is not from an `export *`. Returns whether there is one.
    fn follow_own_export(
        &self,
        circle: u32,
        module: u32,
        name: &'static str,
        path: (Meaning, &[&'static str]),
        found: &mut Vec<Target>,
        seen: &mut Vec<(u32, &'static str, usize)>,
    ) -> bool {
        // A module can export itself as a namespace.
        let key = (module, name, path.1.len());
        if seen.contains(&key) {
            return true;
        }
        seen.push(key);
        let summary = &self.summaries[module as usize];
        if summary.is_opaque || seen.len() > MANY_EXPORTS && path.0 & KEY == 0 {
            found.push(Target::Module(module));
            return true;
        }
        let mut is_found = summary.external.contains(name);
        let locals = summary.exported_as.get(name).map_or(&[][..], Vec::as_slice);
        for local in locals.iter().chain(summary.exported.get(name)) {
            is_found |= self.add_declarations(module as usize, local, path.0, found);
        }
        for local in locals {
            is_found = true;
            for import in summary.imports.get(local).into_iter().flatten() {
                self.follow(circle, import, path, found, seen);
            }
        }
        for import in summary.reexports.get(name).into_iter().flatten() {
            is_found = true;
            self.follow(circle, import, path, found, seen);
        }
        is_found
    }
}

/// The position in the program of `module` if it is not in `circle`.
fn get_position_outside(
    circle: u32,
    module: u32,
    circle_of: &[u32],
    positions: &[u32],
) -> Option<u32> {
    if module & OUTSIDE != 0 {
        return Some(module & !OUTSIDE);
    }
    (circle_of[module as usize] != circle).then(|| positions[module as usize])
}

impl Summary {
    /// `indices` has the numbers of the files with code.
    fn new(
        program: &Program,
        file: P<SourceFile>,
        indices: &FxHashMap<P<SourceFile>, u32>,
    ) -> Self {
        let is_opaque = file.is_declaration_file.get() || ast::is_in_js_file(file.as_node());
        let mut summary = Self { is_opaque, ..Self::default() };
        let module_kind = program.options().get_emit_module_kind();
        let is_for_node = (ModuleKind::NODE16..=ModuleKind::NODE_NEXT).contains(&module_kind);
        let get_module = |specifier: Node, name: &str| {
            let mode = program.get_mode_for_usage_location(file, specifier);
            let module =
                program.get_resolved_module(file, name, mode).filter(|m| m.is_resolved())?;
            let target = program.get_source_file_for_resolved_module(module.resolved_file_name)?;
            let is_common_js = is_for_node
                && mode == ModuleKind::ES_NEXT
                && program.get_implied_node_format_for_emit(target) == ModuleKind::COMMON_JS;
            indices.get(&target).map(|&index| (index, is_common_js))
        };
        let mut specifiers = Specifiers::default();
        for &specifier in file.imports().iter().chain(file.module_augmentations()) {
            if ast::is_string_literal_like(specifier)
                && let Some((module, is_common_js)) = get_module(specifier, specifier.text())
            {
                specifiers.modules.insert(specifier, module);
                if is_common_js {
                    specifiers.of_common_js.insert(specifier);
                }
            }
        }
        let mut with_specifier: Vec<u32> = specifiers.modules.values().copied().collect();
        with_specifier.sort_unstable();
        with_specifier.dedup();
        if let Some(resolved) = program.get_resolved_modules().get(file.path()) {
            summary.implicit = resolved
                .values()
                .filter(|module| module.is_resolved())
                .filter_map(|m| program.get_source_file_for_resolved_module(m.resolved_file_name))
                .filter_map(|target| indices.get(&target).copied())
                .filter(|target| is_opaque || with_specifier.binary_search(target).is_err())
                .collect();
        }
        if let (name, Some(specifier)) = program.get_jsx_runtime_import_specifier(file.path()) {
            summary.implicit.extend(get_module(specifier, &name).map(|(module, _)| module));
        }
        summary.implicit.sort_unstable();
        summary.implicit.dedup();
        if file.is_declaration_file.get() {
            return summary;
        }

        let is_module = ast::is_external_module(file);
        let jsx_names = get_jsx_names(program, file);
        let mut assigned = Vec::new();
        for (at, &statement) in file.statements.nodes().iter().enumerate() {
            let at = at as u32;
            summary.add_declarations(statement, at, &specifiers);
            let mut walk = Walk {
                specifiers: &specifiers,
                jsx_names: &jsx_names,
                result: StatementSummary {
                    is_global: !is_module || ast::is_ambient_module(statement),
                    ..StatementSummary::default()
                },
                assigned: Vec::new(),
                declared: Vec::new(),
                is_in_typed_initializer: false,
                has_flow_in_typed_initializer: false,
                with_seen_body: Vec::new(),
            };
            match statement.kind() {
                Kind::ImportDeclaration | Kind::NamespaceExportDeclaration => {}
                Kind::ExportDeclaration if statement.module_specifier().is_some() => {
                    walk.result.names.modules.extend(specifiers.get(statement.module_specifier()));
                }
                _ => walk.visit(statement, true),
            }
            for name in walk.declared {
                summary.declared.entry(name).or_default().push((at, ANY));
            }
            summary.with_seen_body.append(&mut walk.with_seen_body);
            assigned.extend(walk.assigned.into_iter().map(|name| (name, at)));
            if walk.has_flow_in_typed_initializer {
                walk.result.add_typed_initializers();
            }
            for names in [&mut walk.result.names, &mut walk.result.in_typed_initializers] {
                names.references.sort_unstable();
                names.references.dedup();
            }
            summary.statements.push(walk.result);
        }
        // `this` has the members that all the declarations of a class give it.
        let mut merged = Vec::new();
        for (&name, declarations) in summary.declared.iter().filter(|(_, d)| d.len() > 1) {
            let statements = declarations.iter().map(|&(at, _)| at as usize);
            let circular = statements.filter(|&at| summary.statements[at].names.has_inner_circle);
            merged.extend(circular.map(|at| (at, name)));
        }
        for (at, name) in merged {
            summary.statements[at].names.references.push(Reference::to_anything(name));
        }
        // The type of a variable can come from what is assigned to it, and that of a function from its properties. Every
        // statement leads to the assignments in the control flow of the file anyway, and there can be thousands of them.
        for (name, at) in assigned {
            if !summary.statements[at as usize].is_in_flow
                && let Some(declarations) = summary.declared.get_mut(name)
            {
                declarations.push((at, VALUE | NAMESPACE));
            }
        }
        #[expect(clippy::iter_over_hash_type, reason = "changes each name on its own")]
        for declarations in summary.declared.values_mut() {
            // The instances of a class have the members and base types of the interfaces with its name.
            if declarations.iter().any(|&(_, meaning)| meaning == VALUE | TYPE) {
                for (_, meaning) in declarations.iter_mut().filter(|(_, m)| m & TYPE != 0) {
                    *meaning |= VALUE;
                }
            }
            declarations.sort_unstable();
            declarations.dedup();
        }
        summary
    }

    fn declare(&mut self, name: Option<Node>, at: u32, meaning: Meaning, is_exported: bool) {
        let Some(name) = name else {
            return;
        };
        if ast::is_binding_pattern(name) {
            for element in name.elements() {
                self.declare(element.name(), at, meaning, is_exported);
            }
        } else if ast::is_identifier(name) {
            self.declared.entry(name.text()).or_default().push((at, meaning));
            if is_exported {
                self.exported.insert(name.text());
            }
        }
    }

    fn declare_default(&mut self, at: u32, meaning: Meaning) {
        self.declared.entry("default").or_default().push((at, meaning));
        self.exported.insert("default");
    }

    fn add_declarations(&mut self, statement: Node, at: u32, specifiers: &Specifiers) {
        let has = |modifier| ast::has_syntactic_modifier(statement, modifier);
        let (is_exported, is_default) = (has(ModifierFlags::Export), has(ModifierFlags::Default));
        match statement.kind() {
            Kind::ImportDeclaration => {
                let specifier = statement.module_specifier();
                let (Some(module), Some(clause)) =
                    (specifiers.get(specifier), statement.import_clause())
                else {
                    return;
                };
                let mut add = |name: Node, imports| {
                    self.imports.entry(name.text()).or_default().extend(imports);
                };
                if let Some(name) = clause.name() {
                    add(name, specifiers.get_export(specifier, "default"));
                }
                if let Some(bindings) = clause.as_import_clause().named_bindings {
                    if ast::is_namespace_import(bindings) {
                        if let Some(name) = bindings.name() {
                            add(name, vec![Import::Module(module)]);
                        }
                    } else {
                        for element in bindings.elements() {
                            if let Some(name) = element.name() {
                                let imported = element.property_name().unwrap_or(name);
                                add(name, specifiers.get_export(specifier, imported.text()));
                            }
                        }
                    }
                }
            }
            Kind::ExportDeclaration => {
                let export = statement.as_export_declaration();
                let module = specifiers.get(export.module_specifier);
                let Some(clause) = export.export_clause else {
                    self.stars.extend(module);
                    return;
                };
                let is_outside = export.module_specifier.is_some() && module.is_none();
                if ast::is_namespace_export(clause) {
                    let Some(name) = clause.name() else {
                        return;
                    };
                    if let Some(module) = module {
                        let import = Import::Module(module);
                        self.reexports.entry(name.text()).or_default().push(import);
                    } else {
                        self.external.insert(name.text());
                    }
                    return;
                }
                for element in clause.elements() {
                    let Some(name) = element.name() else {
                        continue;
                    };
                    let local = element.property_name().unwrap_or(name).text();
                    // What `require` returns for the module in Node.js.
                    self.is_opaque |= name.text() == INTERNAL_SYMBOL_NAME_MODULE_EXPORTS;
                    if is_outside {
                        self.external.insert(name.text());
                    } else if module.is_some() {
                        let imports = specifiers.get_export(export.module_specifier, local);
                        self.reexports.entry(name.text()).or_default().extend(imports);
                    } else {
                        self.exported_as.entry(name.text()).or_default().push(local);
                    }
                }
            }
            Kind::ExportAssignment => {
                self.is_opaque |= statement.as_export_assignment().is_export_equals;
                self.declare_default(at, ANY);
            }
            Kind::VariableStatement => {
                let list = statement.as_variable_statement().declaration_list;
                for declaration in list.as_variable_declaration_list().declarations.nodes() {
                    self.declare(declaration.name(), at, VALUE, is_exported);
                }
            }
            Kind::ImportEqualsDeclaration => {
                let reference = statement.as_import_equals_declaration().module_reference;
                self.declare(statement.name(), at, ANY, is_exported);
                if reference.kind() == Kind::ExternalModuleReference
                    && let (Some(module), Some(name)) =
                        (specifiers.get(reference.expression()), statement.name())
                {
                    self.imports.entry(name.text()).or_default().push(Import::Module(module));
                }
            }
            Kind::FunctionDeclaration
            | Kind::ClassDeclaration
            | Kind::InterfaceDeclaration
            | Kind::TypeAliasDeclaration
            | Kind::JSTypeAliasDeclaration
            | Kind::EnumDeclaration
            | Kind::ModuleDeclaration => {
                let meaning = match statement.kind() {
                    Kind::FunctionDeclaration => VALUE,
                    Kind::ClassDeclaration => VALUE | TYPE,
                    Kind::EnumDeclaration | Kind::ModuleDeclaration => ANY,
                    _ => TYPE,
                };
                self.declare(statement.name(), at, meaning, is_exported && !is_default);
                if is_default {
                    self.declare_default(at, meaning);
                }
            }
            _ => {}
        }
    }
}

/// The names that a JSX element in `file` can refer to without having them (`get_jsx_namespace` in the checker).
fn get_jsx_names(program: &Program, file: P<SourceFile>) -> Vec<&'static str> {
    let options = program.options();
    let pragma = |name| {
        let pragma = ast::get_pragma_from_source_file(Some(file), name);
        pragma.and_then(|p| p.args.get("factory")).map_or("", |arg| arg.value.as_str())
    };
    let options = [&options.jsx_factory, &options.jsx_fragment_factory, &options.react_namespace];
    let entities = options.map(|entity| tsrs_core::alloc_str(entity)).into_iter().chain([
        pragma("jsx"),
        pragma("jsxfrag"),
        "React",
    ]);
    entities.filter_map(|e| e.split('.').next()).map(str::trim).filter(|n| !n.is_empty()).collect()
}

/// Collects what one statement refers to.
struct Walk<'a> {
    specifiers: &'a Specifiers,
    jsx_names: &'a [&'static str],
    result: StatementSummary,
    /// The names from the top level of the file that it assigns.
    assigned: Vec<&'static str>,
    /// The names that it declares inside a block.
    declared: Vec<&'static str>,
    is_in_typed_initializer: bool,
    /// An initializer with a written type has something that other statements see.
    has_flow_in_typed_initializer: bool,
    /// The functions where a name outside of the body can mean something in it.
    with_seen_body: Vec<Node>,
}

impl Walk<'_> {
    fn names(&mut self) -> &mut Names {
        if self.is_in_typed_initializer {
            &mut self.result.in_typed_initializers
        } else {
            &mut self.result.names
        }
    }

    /// `is_outside` functions: in the control flow of the file.
    fn visit(&mut self, node: Node, is_outside: bool) {
        if is_outside && is_in_control_flow(node) {
            self.result.is_in_flow = true;
            self.has_flow_in_typed_initializer |= self.is_in_typed_initializer;
        }
        match node.kind() {
            Kind::Identifier => {
                if !is_name_of_parent(node) {
                    let meaning = get_meaning(node) | get_key(node);
                    self.add_reference(node, Reference { names: Box::new([node.text()]), meaning });
                }
                return;
            }
            Kind::PropertyAccessExpression | Kind::QualifiedName => {
                if let Some((first, names)) = get_chain(node) {
                    self.add_reference(first, Reference { names, meaning: ANY | get_key(node) });
                    return;
                }
            }
            Kind::StringLiteral | Kind::NoSubstitutionTemplateLiteral => {
                let module = self.specifiers.get(Some(node));
                self.names().modules.extend(module);
                return;
            }
            Kind::ThisKeyword | Kind::ThisType | Kind::SuperKeyword => {
                self.names().has_inner_circle = true;
                return;
            }
            // `new.target` has the type of the function around it.
            Kind::MetaProperty => {
                self.names().has_inner_circle |=
                    node.as_meta_property().keyword_token == Kind::NewKeyword;
                return;
            }
            Kind::JsxOpeningElement | Kind::JsxSelfClosingElement | Kind::JsxOpeningFragment => {
                let names = self.jsx_names.iter().map(|&name| Reference::to_anything(name));
                self.names().references.extend(names);
            }
            Kind::BinaryExpression => {
                let binary = node.as_binary_expression();
                if ast::is_assignment_operator(binary.operator_token.kind()) {
                    self.add_assigned(binary.left());
                }
            }
            Kind::WhileStatement | Kind::DoStatement | Kind::ForStatement => {
                self.result.has_loop |= is_outside;
            }
            Kind::ForInStatement | Kind::ForOfStatement => {
                if let Some(initializer) = node.initializer() {
                    self.add_assigned(initializer);
                }
                self.result.has_loop |= is_outside;
            }
            Kind::VariableDeclaration if is_outside => self.declare_inside(node),
            // Known inside of the statement without being in `locals` of a node around the name.
            Kind::EnumMember | Kind::ClassExpression | Kind::FunctionExpression => {
                self.declare_inside(node);
            }
            _ if node.parent().is_some_and(|parent| {
                matches!(parent.kind(), Kind::ModuleBlock | Kind::ModuleDeclaration)
            }) =>
            {
                self.declare_inside(node);
            }
            _ => {}
        }
        let is_function = is_function_with_own_flow(node);
        self.result.has_loop |= is_function
            && node.flags().intersects(NodeFlags::HasLoop)
            && node.type_node().is_none();
        let typed_body = get_typed_body(node);
        let typed_initializer = get_typed_initializer(node);
        node.for_each_child(&mut |child| {
            // The body is the last child.
            if typed_body != Some(child) || self.with_seen_body.contains(&node) {
                let around = self.is_in_typed_initializer;
                self.is_in_typed_initializer |= typed_initializer == Some(child);
                self.result.has_typed_initializer |= self.is_in_typed_initializer;
                self.visit(child, is_outside && !is_function);
                self.is_in_typed_initializer = around;
            }
            false
        });
    }

    fn declare_inside(&mut self, node: Node) {
        if ast::is_variable_statement(node) {
            let list = node.as_variable_statement().declaration_list;
            for &declaration in list.as_variable_declaration_list().declarations.nodes() {
                self.declare_inside(declaration);
            }
        } else if let Some(name) = node.name() {
            self.declare_name_inside(name);
        }
    }

    fn declare_name_inside(&mut self, name: Node) {
        if ast::is_binding_pattern(name) {
            for &element in name.elements() {
                self.declare_inside(element);
            }
        } else if ast::is_identifier(name) || ast::is_string_literal_like(name) {
            self.declared.push(name.text()); // An enum member can have a string for a name.
        } else if ast::is_computed_property_name(name)
            && let Some(name) = name.expression().filter(|&n| ast::is_string_literal_like(n))
        {
            self.declared.push(name.text());
        }
    }

    /// `first` is the identifier with the first name.
    fn add_reference(&mut self, first: Node, reference: Reference) {
        if ast::is_this_identifier(first) {
            self.names().has_inner_circle = true; // `typeof this.x`
        } else if !self.is_local(first) {
            self.names().references.push(reference);
        }
    }

    /// `get_local_symbol`. If the name is in the signature of a function and can mean something in its body, that can lead
    /// back to the signature.
    fn get_local_symbol(&mut self, node: Node) -> Option<P<Symbol>> {
        let (symbol, with_seen_body) = get_local_symbol(node);
        self.names().has_inner_circle |= !with_seen_body.is_empty();
        self.with_seen_body.extend(with_seen_body);
        symbol
    }

    /// Whether the identifier `node` means something that is declared inside its top-level statement.
    fn is_local(&mut self, node: Node) -> bool {
        let symbol = self.get_local_symbol(node);
        let start = node.pos().order_key();
        self.names().has_inner_circle |=
            symbol.is_some_and(|s| s.declarations().iter().any(|d| start < d.end().order_key()));
        symbol.is_some()
    }

    /// Adds the variables that an assignment to `left` changes, or a property of them.
    fn add_assigned(&mut self, left: Node) {
        match left.kind() {
            Kind::Identifier => match self.get_local_symbol(left) {
                Some(symbol) => self.names().has_inner_circle |= is_function(symbol),
                None => self.assigned.push(left.text()),
            },
            Kind::PropertyAccessExpression
            | Kind::ElementAccessExpression
            | Kind::ParenthesizedExpression
            | Kind::NonNullExpression
            | Kind::AsExpression
            | Kind::SatisfiesExpression
            | Kind::TypeAssertionExpression => {
                if let Some(object) = left.expression() {
                    self.add_assigned(object);
                }
            }
            // `[a, b] = ...` and `({ a } = ...)`: every name in it.
            Kind::ArrayLiteralExpression | Kind::ObjectLiteralExpression => {
                left.for_each_child(&mut |child| {
                    self.add_assigned_in_pattern(child);
                    false
                });
            }
            _ => {}
        }
    }

    fn add_assigned_in_pattern(&mut self, node: Node) {
        if ast::is_identifier(node) {
            if !self.is_local(node) {
                self.assigned.push(node.text());
            }
        } else {
            node.for_each_child(&mut |child| {
                self.add_assigned_in_pattern(child);
                false
            });
        }
    }
}

fn is_increment(operator: Kind) -> bool {
    matches!(operator, Kind::PlusPlusToken | Kind::MinusMinusToken)
}

/// Whether `node` is in the control flow as a condition, an assignment, or a call that can narrow a variable or not return.
/// For the type of a variable after it the checker can ask for everything in it.
fn is_in_control_flow(node: Node) -> bool {
    match node.kind() {
        Kind::ExpressionStatement
        | Kind::IfStatement
        | Kind::SwitchStatement
        | Kind::TryStatement
        | Kind::WhileStatement
        | Kind::DoStatement
        | Kind::ForStatement
        | Kind::ForInStatement
        | Kind::ForOfStatement
        | Kind::DeleteExpression
        | Kind::ConditionalExpression => true,
        Kind::PrefixUnaryExpression => is_increment(node.as_prefix_unary_expression().operator),
        Kind::PostfixUnaryExpression => is_increment(node.as_postfix_unary_expression().operator),
        Kind::BinaryExpression => {
            let operator = node.as_binary_expression().operator_token.kind();
            operator == Kind::CommaToken
                || ast::is_assignment_operator(operator)
                || ast::is_logical_or_coalescing_binary_operator(operator)
        }
        Kind::CallExpression => {
            ast::is_optional_chain(node)
                || node.expression().filter(|&f| ast::is_property_access_expression(f)).is_some_and(
                    |f| f.name().is_some_and(|name| matches!(name.text(), "push" | "unshift")),
                )
        }
        _ => ast::is_optional_chain(node),
    }
}

/// Whether the identifier `node` is the name of what its parent declares or of a property.
fn is_name_of_parent(node: Node) -> bool {
    node.parent().is_some_and(|parent| {
        !matches!(parent.kind(), Kind::ShorthandPropertyAssignment | Kind::ExportSpecifier)
            && (parent.name() == Some(node)
                || ast::is_binding_element(parent) && parent.property_name() == Some(node))
    })
}

/// What the identifier `node`, which is not in a chain of names, can be of.
fn get_meaning(node: Node) -> Meaning {
    let is_of_anything = node.parent().is_some_and(|parent| {
        matches!(
            parent.kind(),
            Kind::ExportSpecifier | Kind::ExportAssignment | Kind::ImportEqualsDeclaration
        )
    });
    match (is_of_anything, ast::is_part_of_type_node(node) && !ast::is_part_of_type_query(node)) {
        (true, _) => ANY,
        (_, true) => TYPE,
        _ => VALUE | NAMESPACE,
    }
}

/// `KEY` if the name or chain of names `node` is one.
fn get_key(node: Node) -> Meaning {
    let is_key = node.parent().is_some_and(|parent| match parent.kind() {
        Kind::ElementAccessExpression => parent.expression() != Some(node),
        Kind::ExportAssignment | Kind::ImportEqualsDeclaration => true,
        _ => false,
    });
    if is_key { KEY } else { 0 }
}

/// What the checker looks for by the name `node`, a single one or the first in a chain.
fn get_symbol_meaning(node: Node) -> SymbolFlags {
    if ast::is_part_of_type_query(node) {
        return SymbolFlags::Value;
    }
    // In `extends a.b.c` the names are property accesses.
    let mut chain = node;
    while let Some(outer) = chain.parent().filter(|&outer| {
        ast::is_qualified_name(outer)
            || ast::is_property_access_expression(outer) && outer.expression() == Some(chain)
    }) {
        chain = outer;
    }
    match (ast::is_part_of_type_node(chain), chain == node) {
        (_, false) if ast::is_qualified_name(chain) => SymbolFlags::Namespace,
        (true, false) => SymbolFlags::Namespace,
        (true, true) => SymbolFlags::Type,
        _ => SymbolFlags::Value,
    }
}

/// What the identifier `node` means if that is declared inside its top-level statement and not a member of a class, enum
/// or namespace there (`NameResolver.Resolve`). A name outside of the body of a function can mean a variable or function
/// in it, as in `function f(): typeof x { const x = ... }`, or the same as without it. Such functions are returned too.
fn get_local_symbol(node: Node) -> (Option<P<Symbol>>, Vec<Node>) {
    let mut with_seen_body = Vec::new();
    let meaning = get_symbol_meaning(node);
    let mut inner = node;
    while let Some(scope) = inner.parent().filter(|n| n.kind() != Kind::SourceFile) {
        if let Some(symbol) = scope.locals().and_then(|locals| locals.get().get(node.text()))
            && symbol.flags().intersects(meaning)
        {
            if is_seen_from(symbol, scope, inner) {
                return (Some(symbol), with_seen_body);
            }
            if symbol.flags().intersects(SymbolFlags::Variable | SymbolFlags::Function)
                && ast::is_function_like(Some(scope))
            {
                with_seen_body.push(scope);
            }
        }
        inner = scope;
    }
    (None, with_seen_body)
}

/// Whether `symbol` is a function, or a variable with one. An assignment `f.x = ...` declares a property of it.
fn is_function(symbol: P<Symbol>) -> bool {
    symbol.value_declaration().is_some_and(|declaration| {
        let is_variable = ast::is_variable_declaration(declaration);
        ast::is_function_like(if is_variable {
            declaration.initializer()
        } else {
            Some(declaration)
        })
    })
}

/// Whether `symbol`, which `scope` declares, is known in its part `inner`.
fn is_seen_from(symbol: P<Symbol>, scope: Node, inner: Node) -> bool {
    if ast::is_conditional_type_node(scope) {
        // Only the true branch sees what `infer` declares.
        return scope.as_conditional_type_node().true_type == inner;
    }
    if !ast::is_function_like(Some(scope)) || scope.body() == Some(inner) {
        return true;
    }
    // Outside of the body no name from it is known, and in a type parameter no parameter.
    let is_in_signature = ast::is_parameter_declaration(inner) || scope.type_node() == Some(inner);
    symbol.declarations().iter().all(|&declaration| {
        if ast::is_type_parameter_declaration(declaration) {
            is_in_signature || ast::is_type_parameter_declaration(inner)
        } else {
            is_in_signature && ast::is_parameter_declaration(ast::get_root_declaration(declaration))
        }
    })
}

/// `a.b.c` as its first node and its names, if nothing but names is in it.
fn get_chain(node: Node) -> Option<(Node, Box<[&'static str]>)> {
    let mut names = Vec::new();
    let mut left = node;
    loop {
        match left.kind() {
            Kind::Identifier => {
                names.push(left.text());
                names.reverse();
                return Some((left, names.into()));
            }
            Kind::PropertyAccessExpression => {
                names.push(left.name()?.text());
                left = left.expression()?;
            }
            Kind::QualifiedName => {
                let name = left.as_qualified_name();
                names.push(name.right.text());
                left = name.left;
            }
            _ => return None,
        }
    }
}

impl Program {
    pub(crate) fn statement_graph(&self) -> &StatementGraph {
        self.statement_graph.get_or_init(|| make_graph_of_circles(self))
    }

    /// The graph that has `file`: that of the import circles, or one of its statements only.
    pub(crate) fn statement_graph_of(&self, file: P<SourceFile>) -> &StatementGraph {
        let own_graphs = self.own_statement_graphs.get_or_init(|| {
            let circles = get_files_in_circles(self);
            let files = self.files.iter().filter(|&file| !circles.contains_key(file));
            files.map(|&file| (file, Box::default())).collect()
        });
        own_graphs.get(&file).map_or_else(
            || self.statement_graph(),
            |graph| {
                graph.get_or_init(|| {
                    let indices = std::iter::once((file, 0)).collect();
                    make_graph(self, &[file], &[0], &[0], &indices, false)
                })
            },
        )
    }
}
