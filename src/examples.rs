pub struct Example {
    pub title: &'static str,
    pub cmd: &'static str,
    pub comments: &'static str,
}

impl Example {
    pub const fn new(title: &'static str, cmd: &'static str, comments: &'static str) -> Self {
        Self {
            title,
            cmd,
            comments,
        }
    }
}

pub static EXAMPLES: &[Example] = &[
    Example::new(
        "Create a Lua module file from a PNG",
        "brailler reigen-arataka-thirst-trap.png --lua-file reigenthirst.lua",
        "",
    ),
    Example::new(
        "Use the Koenig dithering algorithm (i made the algo btw, that was me :D)",
        "brailler reigen-arataka-thirst-trap.png --dither koenig",
        "",
    ),
];
