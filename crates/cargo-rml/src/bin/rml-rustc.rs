#![feature(rustc_private)]

extern crate rustc_driver;
extern crate rustc_errors;
extern crate rustc_session;

#[macro_use]
extern crate log;

use std::{env, process::Command};

use cargo_rml::options::{Args, RmlArgs};
use clap::*;
use rml::callbacks::*;
use rustc_driver::{compiler_entrypoint, install_ice_hook};
use rustc_errors::DiagCtxtHandle;
use rustc_session::{EarlyDiagCtxt, output::ErrorOutputType};

const BUG_REPORT_URL: &str = "https://github.com/Drodt/rml/issues/new";

/// Added to the end of rustc's own panic report.
fn report_panic(handle: DiagCtxtHandle<'_>) {
    let mut diagnostic = handle.struct_note("RML has panic-ed!");
    diagnostic.note("Oops, that shouldn't have happened, sorry about that.");
    diagnostic.note(format!(
        "Please report this bug over here: {}",
        BUG_REPORT_URL
    ));

    diagnostic.emit();
}

struct DefaultCallbacks;
impl rustc_driver::Callbacks for DefaultCallbacks {}

fn main() {
    let handler = EarlyDiagCtxt::new(ErrorOutputType::default());
    rustc_driver::init_rustc_env_logger(&handler);
    env_logger::init();
    install_ice_hook(BUG_REPORT_URL, report_panic);

    setup_plugin();
}

fn setup_plugin() {
    let mut args = env::args().collect::<Vec<_>>();

    let is_wrapper = args.get(1).map(|s| s.contains("rustc")).unwrap_or(false);

    if is_wrapper {
        args.remove(1);
    }

    let rml_args: RmlArgs = if is_wrapper {
        serde_json::from_str(&std::env::var("RML_ARGS").unwrap()).unwrap()
    } else {
        let all_args = Args::parse_from(&args);
        args = all_args.rust_flags;
        all_args.rml
    };

    let sysroot = sysroot_path();
    args.push(format!("--sysroot={}", sysroot));

    let normal_rustc = args.iter().any(|arg| arg.starts_with("--print"));
    let primary_package = std::env::var("CARGO_PRIMARY_PACKAGE").is_ok();
    let has_contracts = args
        .iter()
        .any(|arg| arg == "rml_contracts" || arg.contains("rml_contracts="));

    // Did the user ask to compile this crate? Either they explicitly invoked
    // `rml-rustc` or this is a primary package.
    let user_asked_for = !is_wrapper || primary_package;
    // eprintln!("{is_wrapper} {primary_package} {has_contracts}");

    if normal_rustc || !(user_asked_for || has_contracts) {
        compiler_entrypoint(&args, &mut DefaultCallbacks {});
    } else {
        args.push("-Cpanic=abort".to_owned());
        args.push("-Coverflow-checks=off".to_owned());
        args.push("-Zcrate-attr=feature(register_tool)".to_owned());
        args.push("-Zcrate-attr=register_tool(rml)".to_owned());
        args.push("-Zcrate-attr=feature(rustc_attrs)".to_owned());
        args.push("-Zcrate-attr=feature(unsized_fn_params)".to_owned());
        args.extend(["--cfg", "rml"].into_iter().map(str::to_owned));
        debug!("rml args={:?}", args);

        let mut callbacks = ExtractSpec::new(rml_args.to_options());

        compiler_entrypoint(&args, &mut callbacks);
    }
}

fn sysroot_path() -> String {
    let toolchain: toml::Value =
        toml::from_str(include_str!("../../../../rust-toolchain.toml")).unwrap();
    let channel = toolchain["toolchain"]["channel"].as_str().unwrap();

    let output = Command::new("rustup")
        .arg("run")
        .arg(channel)
        .arg("rustc")
        .arg("--print")
        .arg("sysroot")
        .output()
        .unwrap();

    String::from_utf8(output.stdout).unwrap().trim().to_owned()
}
