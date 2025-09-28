use {
    crate::{
        cli::{Cli, EXAMPLES_TEMPLATE, INTRO},
        examples::EXAMPLES,
        image_to_braille,
        utils::*,
    },
    clap::{CommandFactory, Parser},
    clap_complete::generate,
    clap_help::{Printer, StylePreset},
    std::{path::PathBuf, str::FromStr},
};

pub fn run() {
    let args = Cli::parse();

    if let Some(img_path) = &args.path {
        if !PathBuf::from_str(img_path).unwrap().exists() {
            eprintln!("Error: File '{}' does not exist", img_path);
            std::process::exit(1);
        }

        let luminance_weights = if let Some(ref w_str) = args.luminance_weights {
            match parse_luminance_weights(w_str) {
                Ok(weights) => Some(weights),
                Err(e) => {
                    eprintln!("Error parsing luminance weights: {}", e);
                    std::process::exit(1);
                }
            }
        } else {
            None
        };

        match image_to_braille(
            args.path.as_ref().unwrap(),
            args.height,
            args.target_width,
            args.threshold,
            &args.dither.unwrap_or_default(),
            args.invert,
            args.filter.unwrap_or_default(),
            args.width_correction,
            luminance_weights,
        ) {
            Ok(braille) => {
                let output = if args.lua_multiline {
                    format_as_lua_multiline(&braille.clone())
                } else if args.lua_file.is_some() {
                    format_as_lua_table(braille.clone())
                } else {
                    braille.clone()
                };

                if let Some(lua_filename) = &args.lua_file {
                    let lua_content = format_as_lua_table(braille.clone());
                    match save_text_file(&lua_content, lua_filename) {
                        Ok(()) => {
                            eprintln!("Saved Lua file: {}", lua_filename);
                            return;
                        }
                        Err(e) => {
                            eprintln!("Error saving Lua file: {}", e);
                            std::process::exit(1);
                        }
                    }
                } else if let Some(output_filename) = &args.output_file {
                    match save_text_file(&output, output_filename) {
                        Ok(()) => {
                            eprintln!("Saved braille text to: {}", output_filename);
                            return;
                        }
                        Err(e) => {
                            eprintln!("Error saving output file: {}", e);
                            std::process::exit(1);
                        }
                    }
                } else {
                    print!("{}", output);
                }
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    }

    if args.help {
        clearscreen::clear().expect("Failed to clear terminal screen");

        let mut printer = Printer::new(Cli::command())
            .with("introduction", INTRO)
            .with("options", clap_help::TEMPLATE_OPTIONS_MERGED_VALUE)
            .with_skin(StylePreset::RosePineMain.create_skin())
            .without("subcommands")
            .without("author");

        printer.set_template("examples", EXAMPLES_TEMPLATE);

        for (i, example) in EXAMPLES.iter().enumerate() {
            printer
                .expander_mut()
                .sub("examples")
                .set("example-number", i + 1)
                .set("example-title", example.title)
                .set("example-cmd", example.cmd)
                .set_md("example-comments", example.comments);
        }

        printer.print_help();

        return;
    }

    if let Some(comp_shell) = args.gen_completions {
        generate(
            comp_shell,
            &mut Cli::command(),
            "imgtobraille",
            &mut std::io::stdout(),
        );
    }
}
