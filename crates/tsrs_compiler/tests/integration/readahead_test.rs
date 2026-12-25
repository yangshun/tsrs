// The parallel loader parses files ahead of the round that loads them (filesparser.rs `Speculation`): the reference
// chain of the libs, the automatic type directives, the synthetic imports and, when project references are loaded from
// their declaration outputs, the files of a program with references. It must load what the rounds alone load.

use std::fmt::Display;
use std::sync::{Arc, Mutex};

use tsrs_ast::{SourceFile, SourceFileParseOptions};
use tsrs_compiler::{
    CompilerHost, Context, Program, ProgramOptions, new_compiler_host, new_program,
};
use tsrs_contentmapper::{self as contentmapper, Mapper, Project};
use tsrs_core::P;
use tsrs_core::tspath::Path;
use tsrs_diagnostics::Message;
use tsrs_tsoptions::{self as tsoptions, ParseConfigHost, ParsedCommandLine};
use tsrs_vfs::{FS, vfstest};

const FILES: &[(&str, &str)] = &[
    (
        "/src/tsconfig.json",
        r#"{
            "compilerOptions": {
                "target": "esnext", "module": "esnext", "moduleResolution": "bundler",
                "jsx": "react-jsx", "importHelpers": true, "types": ["auto", "missing"]
            },
            "files": ["main.tsx", "other.ts"],
            "references": [{ "path": "/ref" }]
        }"#,
    ),
    (
        "/src/main.tsx",
        r#"import "/lib/lib.dom.d.ts"; import { r } from "/ref/r"; import { p } from "pkg"; export const m = [r, p];"#,
    ),
    ("/src/other.ts", r#"/// <reference lib="scripthost" />"#),
    (
        "/ref/tsconfig.json",
        r#"{"compilerOptions":{"composite":true,"outDir":"out"},"files":["r.ts","deep.ts"]}"#,
    ),
    ("/ref/r.ts", "export const r = 1;"),
    ("/ref/deep.ts", "export {};"),
    ("/ref/out/r.d.ts", r#"import "./deep"; export declare const r = 1;"#),
    ("/ref/out/deep.d.ts", "export {};"),
    ("/node_modules/pkg/index.d.ts", r#"export * from "./inner";"#),
    ("/node_modules/pkg/inner.d.ts", "export declare const p: 1;"),
    ("/node_modules/tslib/index.d.ts", "export declare function __rest(): void;"),
    ("/node_modules/react/jsx-runtime.d.ts", r#"import "./types"; export {};"#),
    ("/node_modules/react/types.d.ts", "export {};"),
    (
        "/node_modules/@types/auto/index.d.ts",
        r#"/// <reference lib="es2016" />
/// <reference path="more.d.ts" />"#,
    ),
    ("/node_modules/@types/auto/more.d.ts", "declare var more: 1;"),
    (
        "/lib/lib.esnext.full.d.ts",
        r#"/// <reference lib="es2015" />
/// <reference lib="dom" />"#,
    ),
    ("/lib/lib.es2016.d.ts", r#"/// <reference lib="es2015" />"#),
    ("/lib/lib.es2015.d.ts", r#"/// <reference lib="es5" />"#),
    ("/lib/lib.es5.d.ts", "interface Array<T> {}"),
    ("/lib/lib.dom.d.ts", "interface Window {}"),
    ("/lib/lib.scripthost.d.ts", "interface TextStream {}"),
];

struct ConfigHost(Arc<dyn FS>);

impl ParseConfigHost for ConfigHost {
    fn fs(&self) -> &dyn FS {
        &*self.0
    }
    fn get_current_directory(&self) -> &'static str {
        "/"
    }
}

// Records every parse, as a host with a reference-counted parse cache would.
struct RecordingHost {
    inner: Arc<dyn CompilerHost>,
    parsed: Arc<Mutex<Vec<String>>>,
}

impl CompilerHost for RecordingHost {
    fn fs(&self) -> &dyn FS {
        self.inner.fs()
    }
    fn default_library_path(&self) -> &str {
        self.inner.default_library_path()
    }
    fn get_current_directory(&self) -> &str {
        self.inner.get_current_directory()
    }
    fn trace(&self, msg: &'static Message, args: &[&dyn Display]) {
        self.inner.trace(msg, args);
    }
    fn get_source_file(&self, opts: SourceFileParseOptions) -> Option<P<SourceFile>> {
        let name = opts.file_name.clone();
        let file = self.inner.get_source_file(opts);
        if file.is_some() {
            self.parsed.lock().unwrap().push(name);
        }
        file
    }
    fn get_content_mapped_source_files(
        &self,
        parse_options: SourceFileParseOptions,
        mapper: &Mapper,
    ) -> Result<contentmapper::SourceFiles, contentmapper::Error> {
        self.inner.get_content_mapped_source_files(parse_options, mapper)
    }
    fn content_mapper_project(&self) -> Option<Arc<dyn Project>> {
        self.inner.content_mapper_project()
    }
    fn get_resolved_project_reference(
        &self,
        file_name: &str,
        path: Path,
    ) -> Option<P<ParsedCommandLine>> {
        self.inner.get_resolved_project_reference(file_name, path)
    }
}

// The program of `FILES` and the files its host parsed, sorted.
fn load() -> (&'static Program, Vec<String>) {
    let fs: Arc<dyn FS> = Arc::new(vfstest::from_map(FILES.iter().copied(), true));
    let config_host: &'static ConfigHost = Box::leak(Box::new(ConfigHost(Arc::clone(&fs))));
    let (config, errors) = tsoptions::get_parsed_command_line_of_config_file(
        "/src/tsconfig.json",
        None,
        None,
        config_host,
        None,
    );
    assert_eq!(errors.len(), 0);
    let parsed = Arc::new(Mutex::new(Vec::new()));
    let host = Arc::new(RecordingHost {
        inner: new_compiler_host("/src", fs, "/lib", None, None, None),
        parsed: Arc::clone(&parsed),
    });
    let options = ProgramOptions::new(P::new(config.unwrap()), host);
    let program = new_program(&Context::default(), options).unwrap();
    let mut parsed = std::mem::take(&mut *parsed.lock().unwrap());
    parsed.sort();
    (program, parsed)
}

fn names(program: &Program) -> Vec<&str> {
    program.source_files().iter().map(|file| file.get().file_name()).collect()
}

// The order that the loader's rounds give without reading ahead. `lib.dom.d.ts` is loaded for the import, whose task
// comes before the lib's.
const LOADED: &[&str] = &[
    "/lib/lib.es5.d.ts",
    "/lib/lib.es2015.d.ts",
    "/lib/lib.es2016.d.ts",
    "/lib/lib.scripthost.d.ts",
    "/lib/lib.esnext.full.d.ts",
    "/node_modules/tslib/index.d.ts",
    "/node_modules/react/types.d.ts",
    "/node_modules/react/jsx-runtime.d.ts",
    "/lib/lib.dom.d.ts",
    "/ref/out/deep.d.ts",
    "/ref/out/r.d.ts",
    "/node_modules/pkg/inner.d.ts",
    "/node_modules/pkg/index.d.ts",
    "/src/main.tsx",
    "/src/other.ts",
    "/node_modules/@types/auto/more.d.ts",
    "/node_modules/@types/auto/index.d.ts",
];

#[test]
fn reading_ahead_loads_the_files_of_the_rounds() {
    // The jobs of a parallel load run in any order.
    for _ in 0..50 {
        let (program, parsed) = load();
        assert_eq!(names(program), LOADED);
        // Every parse is a file of the program or is released as a duplicate.
        let mut owned: Vec<String> = LOADED.iter().map(ToString::to_string).collect();
        owned.extend(
            program
                .duplicate_source_files()
                .iter()
                .map(|file| file.parse_options.file_name.clone()),
        );
        owned.sort();
        assert_eq!(parsed, owned);
        // `types` names a package that does not exist.
        assert_eq!(program.get_program_diagnostics().len(), 1);
    }
}
