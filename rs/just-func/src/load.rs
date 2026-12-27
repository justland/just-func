//! Load: read every document, check it against the grammar, resolve every name
//! (spec/semantics.md §3 and §6). Nothing is evaluated here.

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use crate::ast::{Callee, Expr, FnDef, Module, Program, TypeTag};
use crate::core::CoreFn;
use crate::data::Data;
use crate::error::{fail, ErrorKind, Res};
use crate::host::{Limits, Resolver};
use crate::json::parse_json;
use crate::names::{first_segment, is_identifier, is_keyword, is_name, is_operator, is_reserved};
use crate::value::{Func, Str, Value};

/// The only version this implementation supports.
pub(crate) const VERSION: &str = "0.1";

pub(crate) struct LoadConfig<'a> {
    pub(crate) limits: &'a Limits,
    pub(crate) resolver: &'a dyn Resolver,
    /// Granted host functions: name to index.
    pub(crate) granted: &'a BTreeMap<String, u32>,
}

pub(crate) fn load(entry_id: &str, source: &[u8], config: &LoadConfig<'_>) -> Res<Program> {
    let mut loader = Loader {
        config,
        modules: Vec::new(),
        ids: BTreeMap::new(),
        chain: Vec::new(),
        order: Vec::new(),
        source_used: 0,
        sites: 0,
        host_namespaces: config
            .granted
            .keys()
            .map(|name| first_segment(name).to_string())
            .collect(),
    };
    let entry = loader.load_module(entry_id, source)?;
    Ok(Program {
        modules: loader
            .modules
            .into_iter()
            .map(|module| module.expect("every loaded module is complete"))
            .collect(),
        order: loader.order,
        entry,
        sites: loader.sites,
    })
}

struct Loader<'a> {
    config: &'a LoadConfig<'a>,
    /// `None` while the module is being loaded.
    modules: Vec<Option<Module>>,
    ids: BTreeMap<String, u32>,
    /// Ids of the documents being loaded: the import chain.
    chain: Vec<String>,
    order: Vec<u32>,
    source_used: u64,
    sites: u32,
    host_namespaces: BTreeSet<String>,
}

/// The module scope of the document being checked.
#[derive(Default)]
struct ModuleScope {
    aliases: BTreeMap<String, u32>,
    defs: BTreeMap<String, u32>,
}

enum Resolved {
    Local(u32),
    Global(u32, u32),
    Core(CoreFn),
    Host(u32),
}

fn invalid_form<T>(message: &str) -> Res<T> {
    fail(ErrorKind::InvalidForm, message)
}

impl Loader<'_> {
    fn load_module(&mut self, id: &str, text: &[u8]) -> Res<u32> {
        if self.chain.len() as u64 + 1 > self.config.limits.depth as u64 {
            return fail(
                ErrorKind::DepthLimitExceeded,
                "the import chain is longer than the depth budget",
            );
        }
        // Charged before the document is read (rule P10).
        self.source_used = self.source_used.saturating_add(text.len() as u64);
        if self.source_used > self.config.limits.source_bytes {
            return fail(
                ErrorKind::SourceLimitExceeded,
                "the documents are larger than the source-bytes budget",
            );
        }
        let index = self.modules.len() as u32;
        self.modules.push(None);
        self.ids.insert(id.to_string(), index);
        self.chain.push(id.to_string());

        let document = parse_json(text, self.config.limits.depth)?;
        let module = self.check_document(&document, index, id)?;

        self.chain.pop();
        self.modules[index as usize] = Some(module);
        self.order.push(index);
        Ok(index)
    }

    // §3.4
    fn check_document(&mut self, document: &Data, index: u32, id: &str) -> Res<Module> {
        let Data::List(items) = document else {
            return invalid_form("a document is an array that starts with \"just-func\"");
        };
        if items.len() < 2 {
            return invalid_form("a document is [\"just-func\", version, ...]");
        }
        if items[0] != Data::String("just-func".to_string()) {
            return invalid_form("a document starts with \"just-func\"");
        }
        let Data::String(version) = &items[1] else {
            return invalid_form("the version of a document is a string");
        };
        if version != VERSION {
            return fail(
                ErrorKind::UnsupportedVersion,
                format!("version \"{VERSION}\" is the only one supported"),
            );
        }

        let mut scope = ModuleScope::default();
        let mut module = Module {
            defs: Vec::new(),
            exports: BTreeMap::new(),
            body: None,
        };
        // 0: imports may follow; 1: definitions seen; 2: body seen.
        let mut stage = 0;
        for item in &items[2..] {
            let keyword = match item {
                Data::List(parts) => match parts.first() {
                    Some(Data::String(head)) if head == "use" || head == "def" || head == "export" => {
                        Some((head.as_str(), parts))
                    }
                    _ => None,
                },
                _ => None,
            };
            match keyword {
                Some(("use", parts)) => {
                    if stage > 0 {
                        return invalid_form("imports come before definitions and the body");
                    }
                    self.check_use(parts, &mut scope, id)?;
                }
                Some((keyword, parts)) => {
                    if stage > 1 {
                        return invalid_form("definitions come before the body");
                    }
                    stage = 1;
                    if parts.len() != 3 {
                        return invalid_form("a definition is [keyword, name, expression]");
                    }
                    let name = binding_name(&parts[1])?;
                    if scope.aliases.contains_key(name) || scope.defs.contains_key(name) {
                        return fail(
                            ErrorKind::DuplicateDefinition,
                            format!("`{name}` is already defined in this document"),
                        );
                    }
                    let mut locals = Vec::new();
                    let expr = self.check_expr(&parts[2], index, &scope, &mut locals)?;
                    let slot = module.defs.len() as u32;
                    module.defs.push(expr);
                    scope.defs.insert(name.to_string(), slot);
                    if keyword == "export" {
                        module.exports.insert(name.to_string(), slot);
                    }
                }
                None => {
                    if stage > 1 {
                        return invalid_form("a document has at most one body, and it comes last");
                    }
                    stage = 2;
                    let mut locals = Vec::new();
                    module.body = Some(self.check_expr(item, index, &scope, &mut locals)?);
                }
            }
        }
        Ok(module)
    }

    // §3.4 step 5 and §6
    fn check_use(&mut self, parts: &[Data], scope: &mut ModuleScope, importer: &str) -> Res<()> {
        if parts.len() != 3 {
            return invalid_form("an import is [\"use\", alias, specifier]");
        }
        let alias = binding_name(&parts[1])?;
        if scope.aliases.contains_key(alias) {
            return fail(
                ErrorKind::DuplicateDefinition,
                format!("`{alias}` is already defined in this document"),
            );
        }
        if self.host_namespaces.contains(alias) {
            return fail(
                ErrorKind::ReservedIdentifier,
                format!("`{alias}` is the namespace of a host function"),
            );
        }
        let specifier = match &parts[2] {
            Data::String(specifier) if !specifier.is_empty() => specifier,
            _ => return invalid_form("a module specifier is a string that is not empty"),
        };
        let Some(source) = self.config.resolver.resolve(specifier, importer) else {
            return fail(ErrorKind::ModuleNotFound, "no module for this specifier");
        };
        if self.chain.contains(&source.id) {
            return fail(ErrorKind::ImportCycle, "a document imports itself");
        }
        let index = match self.ids.get(&source.id) {
            Some(index) => *index,
            None => self.load_module(&source.id, &source.text)?,
        };
        scope.aliases.insert(alias.to_string(), index);
        Ok(())
    }

    // §3.3
    fn resolve(&self, name: &str, module: u32, scope: &ModuleScope, locals: &[&str]) -> Res<Resolved> {
        if !is_name(name) {
            return fail(ErrorKind::InvalidIdentifier, "this is not a name");
        }
        if is_keyword(name) || is_reserved(name) {
            return fail(ErrorKind::ReservedIdentifier, format!("`{name}` is reserved"));
        }
        let unknown = || fail(ErrorKind::UnknownIdentifier, format!("`{name}` is not defined"));
        if is_identifier(name) {
            if let Some(position) = locals.iter().rposition(|local| *local == name) {
                return Ok(Resolved::Local((locals.len() - 1 - position) as u32));
            }
            if let Some(slot) = scope.defs.get(name) {
                return Ok(Resolved::Global(module, *slot));
            }
            return match CoreFn::from_name(name) {
                Some(function) => Ok(Resolved::Core(function)),
                None => unknown(),
            };
        }
        if is_operator(name) {
            return match CoreFn::from_name(name) {
                Some(function) => Ok(Resolved::Core(function)),
                None => unknown(),
            };
        }
        // A qualified name.
        let alias = first_segment(name);
        if let Some(imported) = scope.aliases.get(alias) {
            let export = &name[alias.len() + 1..];
            let exports = &self.modules[*imported as usize]
                .as_ref()
                .expect("an imported module is complete")
                .exports;
            return match exports.get(export) {
                Some(slot) => Ok(Resolved::Global(*imported, *slot)),
                None => unknown(),
            };
        }
        match self.config.granted.get(name) {
            Some(host) => Ok(Resolved::Host(*host)),
            None => unknown(),
        }
    }

    // §3.5. Recursion is bounded by the nesting of the document (rule P9).
    // Each form is checked by a function of its own, so that the frames left
    // on the native stack at every level of nesting stay small.
    fn check_expr<'d>(
        &mut self,
        data: &'d Data,
        module: u32,
        scope: &ModuleScope,
        locals: &mut Vec<&'d str>,
    ) -> Res<Expr> {
        let items = match data {
            Data::Null => return Ok(Expr::Const(Value::Null)),
            Data::Bool(b) => return Ok(Expr::Const(Value::Bool(*b))),
            Data::Number(n) => return Ok(Expr::Const(Value::Num(*n))),
            Data::String(s) => return Ok(Expr::Const(Value::str(s))),
            Data::Object(entries) => return self.check_object(entries, module, scope, locals),
            Data::List(items) => items,
        };
        let Some(Data::String(head)) = items.first() else {
            return invalid_form("an array is a form: its first element is a keyword or a name");
        };
        match head.as_str() {
            "quote" => check_quote(items),
            "$" => self.check_variable(items, module, scope, locals),
            "if" => self.check_if(items, module, scope, locals),
            "cond" => self.check_cond(items, module, scope, locals),
            "and" | "or" | "do" => self.check_sequence(head, items, module, scope, locals),
            "let" => self.check_let(items, module, scope, locals),
            "fn" => self.check_fn(items, module, scope, locals),
            "just-func" | "use" | "def" | "export" => {
                invalid_form("this keyword is only valid at the top of a document")
            }
            name => self.check_call(name, items, module, scope, locals),
        }
    }

    #[inline(never)]
    fn check_object<'d>(
        &mut self,
        entries: &'d BTreeMap<String, Data>,
        module: u32,
        scope: &ModuleScope,
        locals: &mut Vec<&'d str>,
    ) -> Res<Expr> {
        let mut members = Vec::with_capacity(entries.len());
        for (key, value) in entries {
            let expr = self.check_expr(value, module, scope, locals)?;
            members.push((Str::new(key.clone()), expr));
        }
        Ok(Expr::Object(members))
    }

    #[inline(never)]
    fn check_variable(&mut self, items: &[Data], module: u32, scope: &ModuleScope, locals: &[&str]) -> Res<Expr> {
        let name = match items {
            [_, Data::String(name)] => name,
            _ => return invalid_form("$ takes exactly one name, written as a string"),
        };
        Ok(match self.resolve(name, module, scope, locals)? {
            Resolved::Local(index) => Expr::Local(index),
            Resolved::Global(module, slot) => Expr::Global(module, slot),
            Resolved::Core(function) => Expr::Const(Value::Func(Rc::new(Func::Core(function)))),
            Resolved::Host(host) => Expr::Const(Value::Func(Rc::new(Func::Host(host)))),
        })
    }

    #[inline(never)]
    fn check_if<'d>(
        &mut self,
        items: &'d [Data],
        module: u32,
        scope: &ModuleScope,
        locals: &mut Vec<&'d str>,
    ) -> Res<Expr> {
        if items.len() != 3 && items.len() != 4 {
            return invalid_form("if takes a condition, a result, and optionally another result");
        }
        let condition = self.check_expr(&items[1], module, scope, locals)?;
        let then = self.check_expr(&items[2], module, scope, locals)?;
        let otherwise = match items.get(3) {
            Some(item) => Some(self.check_expr(item, module, scope, locals)?),
            None => None,
        };
        Ok(Expr::If(Box::new((condition, then, otherwise))))
    }

    #[inline(never)]
    fn check_cond<'d>(
        &mut self,
        items: &'d [Data],
        module: u32,
        scope: &ModuleScope,
        locals: &mut Vec<&'d str>,
    ) -> Res<Expr> {
        if items.len() < 2 {
            return invalid_form("cond takes at least one clause");
        }
        let mut clauses = Vec::with_capacity(items.len() - 1);
        for clause in &items[1..] {
            let (test, result) = match clause {
                Data::List(pair) if pair.len() == 2 => (&pair[0], &pair[1]),
                _ => return invalid_form("a cond clause is [condition, result]"),
            };
            let test = self.check_expr(test, module, scope, locals)?;
            let result = self.check_expr(result, module, scope, locals)?;
            clauses.push((test, result));
        }
        Ok(Expr::Cond(clauses))
    }

    /// `and`, `or` and `do`.
    #[inline(never)]
    fn check_sequence<'d>(
        &mut self,
        head: &str,
        items: &'d [Data],
        module: u32,
        scope: &ModuleScope,
        locals: &mut Vec<&'d str>,
    ) -> Res<Expr> {
        if items.len() < 2 {
            return invalid_form("this form takes at least one expression");
        }
        let mut parts = Vec::with_capacity(items.len() - 1);
        for item in &items[1..] {
            parts.push(self.check_expr(item, module, scope, locals)?);
        }
        Ok(match head {
            "and" => Expr::And(parts),
            "or" => Expr::Or(parts),
            _ => Expr::Do(parts),
        })
    }

    #[inline(never)]
    fn check_let<'d>(
        &mut self,
        items: &'d [Data],
        module: u32,
        scope: &ModuleScope,
        locals: &mut Vec<&'d str>,
    ) -> Res<Expr> {
        let (bindings, body) = match items {
            [_, Data::List(bindings), body] => (bindings, body),
            _ => return invalid_form("let is [\"let\", [[name, expression], ...], body]"),
        };
        let outer = locals.len();
        let mut values = Vec::with_capacity(bindings.len());
        for binding in bindings {
            let (name, value) = match binding {
                Data::List(pair) if pair.len() == 2 => (&pair[0], &pair[1]),
                _ => return invalid_form("a let binding is [name, expression]"),
            };
            let name = binding_name(name)?;
            values.push(self.check_expr(value, module, scope, locals)?);
            locals.push(name);
        }
        let body = self.check_expr(body, module, scope, locals)?;
        locals.truncate(outer);
        Ok(Expr::Let(values, Box::new(body)))
    }

    #[inline(never)]
    fn check_fn<'d>(
        &mut self,
        items: &'d [Data],
        module: u32,
        scope: &ModuleScope,
        locals: &mut Vec<&'d str>,
    ) -> Res<Expr> {
        let (parameters, body) = match items {
            [_, Data::List(parameters), body] => (parameters, body),
            _ => return invalid_form("fn is [\"fn\", [parameter, ...], body]"),
        };
        let outer = locals.len();
        let mut tags = Vec::with_capacity(parameters.len());
        for parameter in parameters {
            let (name, tag) = match parameter {
                Data::String(_) => (parameter, None),
                Data::List(pair) if pair.len() == 2 => (&pair[0], Some(&pair[1])),
                _ => return invalid_form("a parameter is a name or [name, type]"),
            };
            let name = binding_name(name)?;
            if locals[outer..].contains(&name) {
                return fail(
                    ErrorKind::DuplicateDefinition,
                    format!("the parameter `{name}` is repeated"),
                );
            }
            let tag = match tag {
                None => None,
                Some(Data::String(tag)) => match TypeTag::from_name(tag) {
                    Some(tag) => Some(tag),
                    None => return invalid_form("unknown parameter type"),
                },
                Some(_) => return invalid_form("a parameter type is a string"),
            };
            tags.push(tag);
            locals.push(name);
        }
        let site = self.sites;
        self.sites += 1;
        let body = self.check_expr(body, module, scope, locals)?;
        locals.truncate(outer);
        Ok(Expr::Fn(Rc::new(FnDef {
            site,
            params: tags,
            body,
        })))
    }

    #[inline(never)]
    fn check_call<'d>(
        &mut self,
        name: &str,
        items: &'d [Data],
        module: u32,
        scope: &ModuleScope,
        locals: &mut Vec<&'d str>,
    ) -> Res<Expr> {
        let callee = match self.resolve(name, module, scope, locals)? {
            Resolved::Local(index) => Callee::Local(index),
            Resolved::Global(module, slot) => Callee::Global(module, slot),
            Resolved::Core(function) => Callee::Core(function),
            Resolved::Host(host) => Callee::Host(host),
        };
        let mut arguments = Vec::with_capacity(items.len() - 1);
        for item in &items[1..] {
            arguments.push(self.check_expr(item, module, scope, locals)?);
        }
        Ok(Expr::Call(callee, arguments))
    }
}

#[inline(never)]
fn check_quote(items: &[Data]) -> Res<Expr> {
    if items.len() != 2 {
        return invalid_form("quote takes exactly one value");
    }
    Ok(Expr::Const(Value::from_document(&items[1])))
}

// §3.2, steps 1 and 2. Duplicates are checked by the caller, which knows the scope.
fn binding_name(data: &Data) -> Res<&str> {
    let Data::String(name) = data else {
        return invalid_form("a name is written as a string");
    };
    if !is_identifier(name) {
        return fail(ErrorKind::InvalidIdentifier, "this is not an identifier");
    }
    if is_keyword(name) || is_reserved(name) || CoreFn::from_name(name).is_some() {
        return fail(ErrorKind::ReservedIdentifier, format!("`{name}` is reserved"));
    }
    Ok(name)
}
