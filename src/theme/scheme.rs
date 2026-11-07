use amane::Color;

pub struct Scheme {
    pub background: Color,
    pub surface: Color,                   //md3 surface container
    pub surface_container_highest: Color, //md3 surface container highest
    pub surface_variant: Color,

    pub primary: Color,
    pub on_primary: Color,
    pub inverse_primary: Color,
    pub secondary: Color,
    pub tertiary: Color,

    pub text: Color,           // md3 on_surface
    pub secondary_text: Color, // md3 on_surface_variant

    pub status_ok: Color,
    pub status_pending: Color,
    pub status_err: Color,

    pub grey_0: Color,
    pub grey_1: Color,
    pub grey_2: Color,
    pub red: Color,
    pub yellow: Color,
    pub green: Color,
    pub blue: Color,
    pub purple: Color,
    pub aqua: Color,
    pub orange: Color,
}

pub const KOUYOU: Scheme = Scheme {
    background: Color::rgb(0x1a, 0x11, 0x10),
    surface: Color::rgb(0x27, 0x1d, 0x1c),
    surface_container_highest: Color::rgb(0x3d, 0x32, 0x31),
    surface_variant: Color::rgb(0x53, 0x43, 0x41),
    primary: Color::rgb(0xff, 0xb4, 0xa9),
    on_primary: Color::rgb(0x56, 0x1e, 0x18),
    inverse_primary: Color::rgb(0x90, 0x4a, 0x41),
    secondary: Color::rgb(0xe7, 0xbd, 0xb7),
    tertiary: Color::rgb(0x3e, 0x2e, 0x04),
    text: Color::rgb(0xf1, 0xde, 0xdc),
    secondary_text: Color::rgb(0xd8, 0xc2, 0xbe),
    status_ok: Color::rgb(0xa7, 0xc0, 0x80),
    status_pending: Color::rgb(0xd3, 0xc6, 0xaa),
    status_err: Color::rgb(0xe6, 0x7e, 0x80),
    grey_0: Color::rgb(0x7a, 0x84, 0x78),
    grey_1: Color::rgb(0x85, 0x92, 0x89),
    grey_2: Color::rgb(0x9d, 0xa9, 0xa0),
    red: Color::rgb(0xe6, 0x7e, 0x80),
    yellow: Color::rgb(0xdb, 0xbc, 0x7f),
    green: Color::rgb(0xa7, 0xc0, 0x80),
    blue: Color::rgb(0x7f, 0xbb, 0xb3),
    purple: Color::rgb(0xd6, 0x99, 0xb6),
    aqua: Color::rgb(0x83, 0xc0, 0x92),
    orange: Color::rgb(0xe6, 0x98, 0x75),
};
