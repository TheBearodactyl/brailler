use {
    crate::{
        dithering::DitherMethod,
        utils::{FilterTypeBearo, Shell},
    },
    clap::Parser,
};

// Format pretty much just taken from [codesort](https://github.com/Canop/codesort/blob/main/src/cli/args.rs)
pub static INTRO: &str = "
**brailler** converts images to braille.

Source & documentation at https://github.com/thebearodactyl/brailler
";

pub static TEMPLATE_OPTIONS_COMPACT_TABLE: &str = "
**Options:**
|:-|:-|
|flags|description|
|---|---|
${option-lines
|`${flags-compact}` `${value-braced}`|${help}${possible_values}${default}|
}
|-
";

pub static EXAMPLES_TEMPLATE: &str = "
**Examples:**

${examples
**${example-number})** ${example-title}: `${example-cmd}`
${example-comments}
}
";

#[derive(Parser)]
#[command(disable_help_flag = true)]
pub struct Cli {
    /// Print help
    #[arg(long)]
    pub help: bool,

    /// Path to the input image
    pub path: Option<String>,

    /// Height to resize image to (width will be scaled proportionally)
    #[arg(short = 'H', long, default_value = "300")]
    pub height: u32,

    /// Target width to resize image to. Overrides proportional scaling from `--height`
    #[arg(long)]
    pub target_width: Option<u32>,

    /// Adjusts image width by this factor after proportional scaling to compensate
    /// for non-square terminal characters. Default (0.45) is for a typical 1:2 (W:H) terminal ratio
    #[arg(long, default_value = "0.45")]
    pub width_correction: f32,

    /// Brightness threshold (0-255, lower = more black pixels)
    #[arg(short, long, default_value = "128")]
    pub threshold: u8,

    /// Dithering method to use
    #[arg(short, long, default_value = "floyd-steinberg")]
    pub dither: DitherMethod,

    /// Invert colors (swap black/white)
    #[arg(short, long)]
    pub invert: bool,

    /// Resize filter type
    #[arg(short = 'f', long)]
    pub filter: Option<FilterTypeBearo>,

    /// Comma-separated weights (R, G, B) for custom color-to-grayscale conversion
    /// Example: 0.2,0.7,0.1. Used before dithering/thresholding
    #[arg(long, value_name = "R,G,B")]
    pub luminance_weights: Option<String>,

    /// Path to save the braille output text instead of printing to standard out
    #[arg(short = 'o', long)]
    pub output_file: Option<String>,

    /// Generate Lua multiline string format
    #[arg(long)]
    pub lua_multiline: bool,

    /// Save to Lua file with return statement (specify output filename)
    #[arg(long)]
    pub lua_file: Option<String>,

    /// Generate completions
    #[arg(hide = true, long, short)]
    pub gen_completions: Option<Shell>,
}
