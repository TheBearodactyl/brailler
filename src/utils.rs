use {
    anyhow::Result,
    clap::{Command, ValueEnum},
    clap_complete::Generator,
    image::{DynamicImage, GrayImage, ImageBuffer, Luma, imageops::FilterType},
    std::{fs::File, io::Write},
};

pub fn format_as_lua_multiline(braille_text: &str) -> String {
    let mut result = String::new();

    for line in braille_text.lines() {
        if !line.is_empty() {
            result.push_str(&format!("[[{}]],\n", line));
        }
    }

    if result.ends_with(",\n") {
        result.truncate(result.len() - 2);
        result.push('\n');
    }

    result
}

pub fn format_as_lua_table(braille_text: String) -> String {
    let mut result = String::from("return {\n");

    for line in braille_text.lines() {
        if !line.is_empty() {
            result.push_str(&format!("  [[{}]],\n", line));
        }
    }

    if result.ends_with(",\n") {
        result.truncate(result.len() - 2);
        result.push('\n');
    }

    result.push_str("}\n");
    result
}

pub fn save_text_file(content: &str, filename: &str) -> Result<(), String> {
    let mut file = File::create(filename)
        .map_err(|e| format!("Failed to create file '{}': {}", filename, e))?;

    file.write_all(content.as_bytes())
        .map_err(|e| format!("Failed to write to file '{}': {}", filename, e))?;

    Ok(())
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug, Default, ValueEnum)]
pub enum FilterTypeBearo {
    Nearest,
    Triangle,
    CatmullRom,
    Gaussian,

    #[default]
    Lanczos3,
}

impl From<FilterTypeBearo> for FilterType {
    fn from(val: FilterTypeBearo) -> Self {
        match val {
            FilterTypeBearo::Nearest => FilterType::Nearest,
            FilterTypeBearo::Triangle => FilterType::Triangle,
            FilterTypeBearo::CatmullRom => FilterType::CatmullRom,
            FilterTypeBearo::Gaussian => FilterType::Gaussian,
            FilterTypeBearo::Lanczos3 => FilterType::Lanczos3,
        }
    }
}

pub fn parse_luminance_weights(s: &str) -> Result<(f32, f32, f32), String> {
    let parts: Vec<&str> = s.split(',').collect();
    if parts.len() != 3 {
        return Err(
            "Luminance weights must be three comma-separated floating-point values (R,G,B)"
                .to_string(),
        );
    }

    let r = parts[0]
        .trim()
        .parse::<f32>()
        .map_err(|_| "Invalid R weight".to_string())?;
    let g = parts[1]
        .trim()
        .parse::<f32>()
        .map_err(|_| "Invalid G weight".to_string())?;
    let b = parts[2]
        .trim()
        .parse::<f32>()
        .map_err(|_| "Invalid B weight".to_string())?;

    if (r + g + b) <= 0.0 {
        return Err("Sum of weights must be greater than zero.".to_string());
    }

    Ok((r, g, b))
}

pub fn rgb_to_luma_weighted(img: &DynamicImage, weights: (f32, f32, f32)) -> GrayImage {
    let rgb_img = img.to_rgb8();
    let (width, height) = rgb_img.dimensions();
    let (r_w, g_w, b_w) = weights;

    let mut gray = ImageBuffer::new(width, height);

    for (x, y, pixel) in rgb_img.enumerate_pixels() {
        let r = pixel[0] as f32;
        let g = pixel[1] as f32;
        let b = pixel[2] as f32;

        let luma = (r * r_w + g * g_w + b * b_w).clamp(0.0, 255.0) as u8;
        gray.put_pixel(x, y, Luma([luma]));
    }
    gray
}

#[derive(Debug, ValueEnum, Clone)]
pub enum Shell {
    Bash,
    Elvish,
    Fish,
    PowerShell,
    Zsh,
    NuShell,
}

impl Generator for Shell {
    fn file_name(&self, name: &str) -> String {
        match self {
            Shell::Bash => format!("{}.bash", name),
            Shell::Elvish => format!("{}.elv", name),
            Shell::Fish => format!("{}.fish", name),
            Shell::PowerShell => format!("_{}.ps1", name),
            Shell::Zsh => format!("_{}", name),
            Shell::NuShell => clap_complete_nushell::Nushell.file_name(name),
        }
    }

    fn generate(&self, cmd: &Command, buf: &mut dyn std::io::Write) {
        match self {
            Shell::Bash => clap_complete::shells::Bash.generate(cmd, buf),
            Shell::Elvish => clap_complete::shells::Elvish.generate(cmd, buf),
            Shell::Fish => clap_complete::shells::Fish.generate(cmd, buf),
            Shell::PowerShell => clap_complete::shells::PowerShell.generate(cmd, buf),
            Shell::Zsh => clap_complete::shells::Zsh.generate(cmd, buf),
            Shell::NuShell => clap_complete_nushell::Nushell.generate(cmd, buf),
        }
    }
}
