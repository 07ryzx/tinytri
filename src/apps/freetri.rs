use crate::apps::freely::FreeLy;
use crate::fb::{lerp_color, rgb, rgba, Framebuffer};
use crate::window::{vk, MouseButton, PresentMode, WindowMode, WindowOptions};
use crate::Window;

pub const W: usize = 1280;
pub const H: usize = 720;
pub const STAGE_COUNT: usize = 10;

const INK: u32 = 0xFF161618;
const INK_SOFT: u32 = 0xFF3E3E44;
const MUTED: u32 = 0xFF7B7B80;
const PAPER: u32 = 0xFFF7F6F2;
const RED: u32 = 0xFFC92A2A;
const TEAL: u32 = 0xFF2A9D8F;
const AMBER: u32 = 0xFFE09124;

const PLAYER_W: f32 = 24.0;
const PLAYER_H: f32 = 38.0;
const RUN_SPEED: f32 = 345.0;
const ACCEL_GROUND: f32 = 3400.0;
const ACCEL_AIR: f32 = 2500.0;
const AIR_DRAG: f32 = 1550.0;
const GRAVITY: f32 = 2200.0;
const MAX_FALL: f32 = 1350.0;
const WALL_SLIDE_MAX: f32 = 170.0;
const JUMP_VEL: f32 = -795.0;
const WALL_JUMP_VX: f32 = 395.0;
const WALL_JUMP_VY: f32 = -765.0;
const BOUNCE_VEL: f32 = -1060.0;
const DASH_SPEED: f32 = 840.0;
const DASH_TIME: f32 = 0.135;
const DASH_COOLDOWN: f32 = 0.22;
const COYOTE: f32 = 0.10;
const JUMP_BUFFER: f32 = 0.12;
const STEP: f32 = 1.0 / 120.0;

#[derive(Clone, Copy)]
struct StageBg {
    top: u32,
    bot: u32,
    far: u32,
    near: u32,
    accent: u32,
    rain: bool,
    stars: bool,
    dark: bool,
}

fn stage_bg(idx: usize) -> StageBg {
    match idx {
        // 01: quiet morning station
        0 => StageBg { top: rgb(238, 240, 244), bot: rgb(218, 222, 230), far: rgb(200, 206, 218), near: rgb(178, 185, 198), accent: rgb(120, 140, 170), rain: false, stars: false, dark: false },
        // 02: brickline afternoon
        1 => StageBg { top: rgb(246, 240, 232), bot: rgb(232, 218, 204), far: rgb(218, 204, 192), near: rgb(198, 180, 168), accent: rgb(186, 118, 92), rain: false, stars: false, dark: false },
        // 03: concrete stairwell
        2 => StageBg { top: rgb(230, 232, 234), bot: rgb(204, 206, 210), far: rgb(188, 190, 196), near: rgb(166, 168, 174), accent: rgb(90, 96, 106), rain: false, stars: false, dark: false },
        // 04: crosswalk mist
        3 => StageBg { top: rgb(224, 234, 232), bot: rgb(198, 214, 210), far: rgb(180, 198, 194), near: rgb(154, 176, 172), accent: rgb(72, 134, 124), rain: false, stars: false, dark: false },
        // 05: rainy subway drop
        4 => StageBg { top: rgb(196, 204, 218), bot: rgb(164, 174, 192), far: rgb(146, 156, 176), near: rgb(124, 134, 156), accent: rgb(72, 98, 140), rain: true, stars: false, dark: false },
        // 06: skyline golden hour
        5 => StageBg { top: rgb(248, 224, 202), bot: rgb(234, 190, 162), far: rgb(212, 168, 150), near: rgb(186, 140, 128), accent: rgb(208, 112, 78), rain: false, stars: false, dark: false },
        // 07: billboard lavender dusk
        6 => StageBg { top: rgb(222, 216, 236), bot: rgb(196, 186, 220), far: rgb(176, 164, 204), near: rgb(148, 136, 180), accent: rgb(118, 92, 168), rain: false, stars: false, dark: false },
        // 08: midnight chase
        7 => StageBg { top: rgb(28, 32, 48), bot: rgb(48, 52, 76), far: rgb(36, 40, 62), near: rgb(24, 26, 42), accent: rgb(204, 62, 62), rain: true, stars: true, dark: true },
        // 09: dawn crane yard
        8 => StageBg { top: rgb(236, 232, 222), bot: rgb(212, 208, 194), far: rgb(192, 188, 174), near: rgb(168, 164, 150), accent: rgb(198, 142, 54), rain: false, stars: false, dark: false },
        // 10: starry penthouse finale
        _ => StageBg { top: rgb(22, 24, 38), bot: rgb(44, 48, 72), far: rgb(32, 36, 56), near: rgb(20, 22, 36), accent: rgb(232, 178, 86), rain: false, stars: true, dark: true },
    }
}

#[derive(Clone, Copy)]
struct Solid {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    base_x: f32,
    base_y: f32,
    move_x: f32,
    move_y: f32,
    speed: f32,
    phase: f32,
    dx: f32,
    dy: f32,
}

impl Solid {
    fn building(x: f32, y: f32, w: f32, h: f32) -> Self {
        Solid { x, y, w, h, base_x: x, base_y: y, move_x: 0.0, move_y: 0.0, speed: 0.0, phase: 0.0, dx: 0.0, dy: 0.0 }
    }

    fn crane(x: f32, y: f32, w: f32, h: f32, move_x: f32, move_y: f32, speed: f32, phase: f32) -> Self {
        Solid { x, y, w, h, base_x: x, base_y: y, move_x, move_y, speed, phase, dx: 0.0, dy: 0.0 }
    }

    fn ledge(x: f32, y: f32, w: f32) -> Self {
        Solid { x, y, w, h: 18.0, base_x: x, base_y: y, move_x: 0.0, move_y: 0.0, speed: 0.0, phase: 0.0, dx: 0.0, dy: 0.0 }
    }

    fn update(&mut self, t: f32) {
        if self.speed == 0.0 {
            self.dx = 0.0;
            self.dy = 0.0;
            return;
        }
        let s = (t * self.speed + self.phase).sin();
        let nx = self.base_x + self.move_x * s;
        let ny = self.base_y + self.move_y * s;
        self.dx = nx - self.x;
        self.dy = ny - self.y;
        self.x = nx;
        self.y = ny;
    }

    #[inline]
    fn overlaps(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        x < self.x + self.w && x + w > self.x && y < self.y + self.h && y + h > self.y
    }
}

#[derive(Clone, Copy)]
struct Spike {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Spike {
    fn overlaps_forgiving(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let pad = 5.0;
        x + w > self.x + pad && x < self.x + self.w - pad && y + h > self.y + pad && y < self.y + self.h
    }
}

#[derive(Clone, Copy)]
struct Bounce {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    squash: f32,
}

#[derive(Clone, Copy)]
struct Shard {
    x: f32,
    y: f32,
    collected: bool,
}

#[derive(Clone, Copy)]
struct Crystal {
    x: f32,
    y: f32,
    respawn: f32,
}

#[derive(Clone, Copy)]
struct Checkpoint {
    x: f32,
    y: f32,
    active: bool,
}

#[derive(Clone, Copy)]
struct Police {
    x: f32,
    y: f32,
    min_x: f32,
    max_x: f32,
    dir: f32,
    speed: f32,
}

impl Police {
    fn new(x0: f32, x1: f32, ground_y: f32, speed: f32) -> Self {
        let mid = (x0 + x1) * 0.5;
        Police { x: mid, y: ground_y - 38.0, min_x: x0, max_x: x1 - 24.0, dir: 1.0, speed }
    }

    fn update(&mut self, dt: f32) {
        self.x += self.dir * self.speed * dt;
        if self.x <= self.min_x {
            self.x = self.min_x;
            self.dir = 1.0;
        } else if self.x >= self.max_x {
            self.x = self.max_x;
            self.dir = -1.0;
        }
    }

    fn catches(&self, px: f32, py: f32, pw: f32, ph: f32) -> bool {
        let pad = 6.0;
        px + pw > self.x + pad && px < self.x + 24.0 - pad && py + ph > self.y + pad && py < self.y + 38.0
    }
}

#[derive(Clone, Copy)]
struct Friend {
    name: &'static str,
    x: f32,
    y: f32,
    color: u32,
    facing: f32,
    lines: &'static [(&'static str, &'static str)],
    talked: bool,
}

#[derive(Clone, Copy)]
struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    size: f32,
    color: u32,
}

#[derive(Clone, Copy)]
struct Ghost {
    x: f32,
    y: f32,
    life: f32,
    skew: f32,
}

struct Level {
    name: &'static str,
    world_w: f32,
    spawn: (f32, f32),
    goal: (f32, f32),
    solids: Vec<Solid>,
    spikes: Vec<Spike>,
    bounces: Vec<Bounce>,
    shards: Vec<Shard>,
    crystals: Vec<Crystal>,
    checkpoints: Vec<Checkpoint>,
    police: Vec<Police>,
    friends: Vec<Friend>,
    intro_lines: &'static [(&'static str, &'static str)],
}

const STAGE_NAMES: [&str; STAGE_COUNT] = [
    "alley start",
    "brickline",
    "stairwell",
    "crosswalk",
    "subway drop",
    "skyline",
    "billboard",
    "chase",
    "crane yard",
    "penthouse",
];

fn build_level(idx: usize) -> Level {
    let idx = idx.min(STAGE_COUNT - 1);
    let name = STAGE_NAMES[idx];
    match idx {
        0 => Level {
            name,
            world_w: 3200.0,
            spawn: (70.0, 560.0 - PLAYER_H),
            goal: (3020.0, 440.0),
            solids: vec![
                Solid::building(0.0, 560.0, 760.0, 260.0),
                Solid::building(910.0, 560.0, 620.0, 260.0),
                Solid::building(1680.0, 540.0, 560.0, 280.0),
                Solid::building(2380.0, 490.0, 320.0, 330.0),
                Solid::building(2800.0, 440.0, 400.0, 380.0),
                Solid::ledge(320.0, 445.0, 150.0),
                Solid::ledge(520.0, 360.0, 130.0),
                Solid::ledge(1120.0, 450.0, 140.0),
            ],
            spikes: vec![Spike { x: 1860.0, y: 520.0, w: 64.0, h: 20.0 }],
            bounces: vec![Bounce { x: 2120.0, y: 524.0, w: 56.0, h: 16.0, squash: 0.0 }],
            shards: vec![
                Shard { x: 395.0, y: 400.0, collected: false },
                Shard { x: 585.0, y: 315.0, collected: false },
                Shard { x: 835.0, y: 475.0, collected: false },
                Shard { x: 1190.0, y: 405.0, collected: false },
                Shard { x: 2540.0, y: 410.0, collected: false },
            ],
            crystals: vec![],
            checkpoints: vec![Checkpoint { x: 1360.0, y: 560.0, active: false }],
            police: vec![],
            friends: vec![Friend {
                name: "mika",
                x: 240.0,
                y: 560.0 - 38.0,
                color: rgb(62, 118, 178),
                facing: -1.0,
                talked: false,
                lines: &[
                    ("mika", "tri! you actually woke up before noon."),
                    ("tri d.", "barely. i dreamt my alarm was a microwave."),
                    ("mika", "you left your konbini apron on my couch again."),
                    ("tri d.", "keep it. i think i just wanna run today."),
                    ("mika", "then run to the gate. i'll save you a melonpan."),
                ],
            }],
            intro_lines: &[
                ("tri d.", "21 years old. moved from osaka. still broke."),
                ("tri d.", "at least nobody charges rent for the rooftops."),
            ],
        },
        1 => Level {
            name,
            world_w: 3300.0,
            spawn: (70.0, 560.0 - PLAYER_H),
            goal: (3120.0, 420.0),
            solids: vec![
                Solid::building(0.0, 560.0, 640.0, 260.0),
                Solid::building(790.0, 520.0, 760.0, 300.0),
                Solid::building(1690.0, 560.0, 600.0, 260.0),
                Solid::building(2430.0, 480.0, 340.0, 340.0),
                Solid::building(2870.0, 420.0, 430.0, 400.0),
                Solid::ledge(990.0, 390.0, 220.0),
                Solid::ledge(1860.0, 430.0, 150.0),
            ],
            spikes: vec![
                Spike { x: 420.0, y: 540.0, w: 64.0, h: 20.0 },
                Spike { x: 1760.0, y: 540.0, w: 64.0, h: 20.0 },
            ],
            bounces: vec![Bounce { x: 2180.0, y: 544.0, w: 56.0, h: 16.0, squash: 0.0 }],
            shards: vec![
                Shard { x: 452.0, y: 470.0, collected: false },
                Shard { x: 1100.0, y: 345.0, collected: false },
                Shard { x: 1610.0, y: 460.0, collected: false },
                Shard { x: 1935.0, y: 385.0, collected: false },
                Shard { x: 2600.0, y: 420.0, collected: false },
            ],
            crystals: vec![Crystal { x: 2340.0, y: 380.0, respawn: 0.0 }],
            checkpoints: vec![Checkpoint { x: 1440.0, y: 520.0, active: false }],
            police: vec![],
            friends: vec![Friend {
                name: "ren",
                x: 860.0,
                y: 520.0 - 38.0,
                color: rgb(88, 146, 108),
                facing: -1.0,
                talked: false,
                lines: &[
                    ("ren", "yo. you still haven't called your mom back?"),
                    ("tri d.", "if i call, she'll ask if i'm eating vegetables."),
                    ("ren", "are you?"),
                    ("tri d.", "...cup ramen has green flakes in it."),
                    ("ren", "yeah okay. press shift to dash, ramen queen."),
                ],
            }],
            intro_lines: &[],
        },
        2 => Level {
            name,
            world_w: 3300.0,
            spawn: (70.0, 560.0 - PLAYER_H),
            goal: (3120.0, 300.0),
            solids: vec![
                Solid::building(0.0, 560.0, 480.0, 260.0),
                Solid::building(480.0, 220.0, 56.0, 360.0),
                Solid::building(710.0, 150.0, 56.0, 450.0),
                Solid::building(766.0, 560.0, 680.0, 260.0),
                Solid::ledge(766.0, 300.0, 200.0),
                Solid::building(1580.0, 460.0, 460.0, 360.0),
                Solid::building(2170.0, 200.0, 54.0, 320.0),
                Solid::building(2390.0, 140.0, 54.0, 380.0),
                Solid::building(2444.0, 300.0, 856.0, 520.0),
            ],
            spikes: vec![
                Spike { x: 980.0, y: 540.0, w: 96.0, h: 20.0 },
                Spike { x: 1750.0, y: 440.0, w: 64.0, h: 20.0 },
            ],
            bounces: vec![Bounce { x: 1940.0, y: 444.0, w: 56.0, h: 16.0, squash: 0.0 }],
            shards: vec![
                Shard { x: 625.0, y: 420.0, collected: false },
                Shard { x: 625.0, y: 270.0, collected: false },
                Shard { x: 866.0, y: 250.0, collected: false },
                Shard { x: 2305.0, y: 380.0, collected: false },
                Shard { x: 2305.0, y: 220.0, collected: false },
            ],
            crystals: vec![Crystal { x: 1510.0, y: 410.0, respawn: 0.0 }],
            checkpoints: vec![Checkpoint { x: 1640.0, y: 460.0, active: false }],
            police: vec![],
            friends: vec![Friend {
                name: "hana",
                x: 2640.0,
                y: 300.0 - 38.0,
                color: rgb(196, 132, 68),
                facing: -1.0,
                talked: false,
                lines: &[
                    ("hana", "my knees hurt just watching you climb that."),
                    ("tri d.", "same, honestly. i just pretend i'm 16."),
                    ("hana", "do you ever miss the trains back home?"),
                    ("tri d.", "only when it's raining and the vending machine is out of corn soup."),
                ],
            }],
            intro_lines: &[],
        },
        3 => Level {
            name,
            world_w: 3400.0,
            spawn: (70.0, 560.0 - PLAYER_H),
            goal: (3220.0, 380.0),
            solids: vec![
                Solid::building(0.0, 560.0, 520.0, 260.0),
                Solid::crane(710.0, 500.0, 140.0, 16.0, 120.0, 0.0, 1.5, 0.0),
                Solid::building(1040.0, 520.0, 580.0, 300.0),
                Solid::crane(1770.0, 440.0, 140.0, 16.0, 0.0, 110.0, 1.6, 0.5),
                Solid::building(2050.0, 380.0, 460.0, 440.0),
                Solid::crane(2690.0, 430.0, 140.0, 16.0, 110.0, 0.0, 1.8, 1.2),
                Solid::building(3020.0, 380.0, 380.0, 440.0),
            ],
            spikes: vec![Spike { x: 1300.0, y: 500.0, w: 64.0, h: 20.0 }],
            bounces: vec![Bounce { x: 2400.0, y: 364.0, w: 56.0, h: 16.0, squash: 0.0 }],
            shards: vec![
                Shard { x: 780.0, y: 430.0, collected: false },
                Shard { x: 1330.0, y: 420.0, collected: false },
                Shard { x: 1840.0, y: 310.0, collected: false },
                Shard { x: 2280.0, y: 320.0, collected: false },
                Shard { x: 2760.0, y: 350.0, collected: false },
            ],
            crystals: vec![Crystal { x: 1990.0, y: 330.0, respawn: 0.0 }],
            checkpoints: vec![Checkpoint { x: 1120.0, y: 520.0, active: false }, Checkpoint { x: 2110.0, y: 380.0, active: false }],
            police: vec![],
            friends: vec![],
            intro_lines: &[("tri d.", "my boss texted 'we need to talk'."), ("tri d.", "yeah i'm definitely staying up here for a bit.")],
        },
        4 => Level {
            name,
            world_w: 3350.0,
            spawn: (70.0, 360.0 - PLAYER_H),
            goal: (3160.0, 480.0),
            solids: vec![
                Solid::building(0.0, 360.0, 420.0, 460.0),
                Solid::building(580.0, 480.0, 420.0, 340.0),
                Solid::building(1160.0, 580.0, 640.0, 240.0),
                Solid::ledge(1360.0, 440.0, 150.0),
                Solid::building(1940.0, 500.0, 500.0, 320.0),
                Solid::crane(2580.0, 440.0, 130.0, 16.0, 90.0, -70.0, 1.7, 0.0),
                Solid::building(2940.0, 480.0, 410.0, 340.0),
            ],
            spikes: vec![
                Spike { x: 760.0, y: 460.0, w: 64.0, h: 20.0 },
                Spike { x: 1260.0, y: 560.0, w: 80.0, h: 20.0 },
                Spike { x: 1560.0, y: 560.0, w: 80.0, h: 20.0 },
                Spike { x: 2140.0, y: 480.0, w: 64.0, h: 20.0 },
            ],
            bounces: vec![
                Bounce { x: 1700.0, y: 564.0, w: 56.0, h: 16.0, squash: 0.0 },
                Bounce { x: 2340.0, y: 484.0, w: 56.0, h: 16.0, squash: 0.0 },
            ],
            shards: vec![
                Shard { x: 500.0, y: 360.0, collected: false },
                Shard { x: 1435.0, y: 390.0, collected: false },
                Shard { x: 1860.0, y: 410.0, collected: false },
                Shard { x: 2640.0, y: 320.0, collected: false },
                Shard { x: 2840.0, y: 380.0, collected: false },
            ],
            crystals: vec![
                Crystal { x: 1080.0, y: 460.0, respawn: 0.0 },
                Crystal { x: 2810.0, y: 400.0, respawn: 0.0 },
            ],
            checkpoints: vec![Checkpoint { x: 2000.0, y: 500.0, active: false }],
            police: vec![],
            friends: vec![Friend {
                name: "ken",
                x: 200.0,
                y: 360.0 - 38.0,
                color: rgb(118, 92, 168),
                facing: -1.0,
                talked: false,
                lines: &[
                    ("ken", "it always rains when you forget an umbrella."),
                    ("tri d.", "i brought one. i just forgot it on the train."),
                    ("ken", "...classic tri."),
                    ("tri d.", "shut up and wish me luck."),
                ],
            }],
            intro_lines: &[],
        },
        5 => Level {
            name,
            world_w: 3450.0,
            spawn: (70.0, 420.0 - PLAYER_H),
            goal: (3260.0, 300.0),
            solids: vec![
                Solid::building(0.0, 420.0, 420.0, 400.0),
                Solid::crane(610.0, 400.0, 140.0, 16.0, 120.0, 0.0, 1.9, 0.2),
                Solid::building(940.0, 360.0, 520.0, 460.0),
                Solid::crane(1640.0, 380.0, 130.0, 16.0, 110.0, 60.0, 1.8, 1.0),
                Solid::building(2020.0, 480.0, 540.0, 340.0),
                Solid::building(2700.0, 380.0, 320.0, 440.0),
                Solid::building(3120.0, 300.0, 330.0, 520.0),
            ],
            spikes: vec![
                Spike { x: 1140.0, y: 340.0, w: 64.0, h: 20.0 },
                Spike { x: 2220.0, y: 460.0, w: 80.0, h: 20.0 },
                Spike { x: 2840.0, y: 360.0, w: 64.0, h: 20.0 },
            ],
            bounces: vec![Bounce { x: 2460.0, y: 464.0, w: 56.0, h: 16.0, squash: 0.0 }],
            shards: vec![
                Shard { x: 680.0, y: 330.0, collected: false },
                Shard { x: 1220.0, y: 260.0, collected: false },
                Shard { x: 1700.0, y: 280.0, collected: false },
                Shard { x: 2280.0, y: 380.0, collected: false },
                Shard { x: 3060.0, y: 240.0, collected: false },
            ],
            crystals: vec![
                Crystal { x: 1540.0, y: 320.0, respawn: 0.0 },
                Crystal { x: 2620.0, y: 330.0, respawn: 0.0 },
            ],
            checkpoints: vec![Checkpoint { x: 2080.0, y: 480.0, active: false }],
            police: vec![],
            friends: vec![],
            intro_lines: &[("tri d.", "everything looks so small from up here."), ("tri d.", "kind of nice. kinda lonely too.")],
        },
        6 => Level {
            name,
            world_w: 3400.0,
            spawn: (70.0, 560.0 - PLAYER_H),
            goal: (3220.0, 260.0),
            solids: vec![
                Solid::building(0.0, 560.0, 440.0, 260.0),
                Solid::building(580.0, 260.0, 44.0, 300.0),
                Solid::building(780.0, 180.0, 44.0, 360.0),
                Solid::building(960.0, 500.0, 500.0, 320.0),
                Solid::ledge(1600.0, 430.0, 140.0),
                Solid::ledge(1860.0, 350.0, 140.0),
                Solid::building(2120.0, 520.0, 460.0, 300.0),
                Solid::building(2700.0, 220.0, 44.0, 300.0),
                Solid::building(2900.0, 150.0, 44.0, 360.0),
                Solid::building(2944.0, 260.0, 456.0, 560.0),
            ],
            spikes: vec![
                Spike { x: 1140.0, y: 480.0, w: 64.0, h: 20.0 },
                Spike { x: 2290.0, y: 500.0, w: 96.0, h: 20.0 },
            ],
            bounces: vec![
                Bounce { x: 360.0, y: 544.0, w: 56.0, h: 16.0, squash: 0.0 },
                Bounce { x: 1360.0, y: 484.0, w: 56.0, h: 16.0, squash: 0.0 },
                Bounce { x: 2490.0, y: 504.0, w: 56.0, h: 16.0, squash: 0.0 },
            ],
            shards: vec![
                Shard { x: 695.0, y: 380.0, collected: false },
                Shard { x: 695.0, y: 240.0, collected: false },
                Shard { x: 1670.0, y: 380.0, collected: false },
                Shard { x: 1930.0, y: 300.0, collected: false },
                Shard { x: 2820.0, y: 320.0, collected: false },
            ],
            crystals: vec![
                Crystal { x: 890.0, y: 340.0, respawn: 0.0 },
                Crystal { x: 2040.0, y: 300.0, respawn: 0.0 },
            ],
            checkpoints: vec![Checkpoint { x: 1020.0, y: 500.0, active: false }, Checkpoint { x: 2180.0, y: 520.0, active: false }],
            police: vec![],
            friends: vec![],
            intro_lines: &[],
        },
        7 => Level {
            name,
            world_w: 3600.0,
            spawn: (70.0, 520.0 - PLAYER_H),
            goal: (3420.0, 420.0),
            solids: vec![
                Solid::building(0.0, 520.0, 520.0, 300.0),
                Solid::building(780.0, 520.0, 660.0, 300.0),
                Solid::building(1700.0, 480.0, 620.0, 340.0),
                Solid::building(2560.0, 520.0, 580.0, 300.0),
                Solid::building(3260.0, 420.0, 340.0, 400.0),
                Solid::ledge(1000.0, 390.0, 160.0),
                Solid::ledge(1920.0, 350.0, 160.0),
                Solid::ledge(2780.0, 390.0, 160.0),
            ],
            spikes: vec![
                Spike { x: 920.0, y: 500.0, w: 64.0, h: 20.0 },
                Spike { x: 1820.0, y: 460.0, w: 64.0, h: 20.0 },
                Spike { x: 2680.0, y: 500.0, w: 64.0, h: 20.0 },
            ],
            bounces: vec![Bounce { x: 3040.0, y: 504.0, w: 56.0, h: 16.0, squash: 0.0 }],
            shards: vec![
                Shard { x: 650.0, y: 420.0, collected: false },
                Shard { x: 1080.0, y: 340.0, collected: false },
                Shard { x: 1570.0, y: 400.0, collected: false },
                Shard { x: 2000.0, y: 300.0, collected: false },
                Shard { x: 2860.0, y: 340.0, collected: false },
            ],
            crystals: vec![
                Crystal { x: 650.0, y: 460.0, respawn: 0.0 },
                Crystal { x: 1570.0, y: 440.0, respawn: 0.0 },
                Crystal { x: 2430.0, y: 430.0, respawn: 0.0 },
            ],
            checkpoints: vec![Checkpoint { x: 1750.0, y: 480.0, active: false }],
            police: vec![Police::new(1920.0, 2240.0, 480.0, 88.0)],
            friends: vec![],
            intro_lines: &[("tri d.", "oh great. one grumpy red guy on night shift.")],
        },
        8 => Level {
            name,
            world_w: 3550.0,
            spawn: (70.0, 540.0 - PLAYER_H),
            goal: (3360.0, 280.0),
            solids: vec![
                Solid::building(0.0, 540.0, 380.0, 280.0),
                Solid::crane(560.0, 480.0, 130.0, 16.0, 110.0, 0.0, 2.0, 0.0),
                Solid::crane(940.0, 410.0, 130.0, 16.0, 0.0, 110.0, 2.0, 0.8),
                Solid::building(1260.0, 460.0, 420.0, 360.0),
                Solid::crane(1860.0, 400.0, 120.0, 16.0, 90.0, -60.0, 2.1, 0.4),
                Solid::crane(2240.0, 340.0, 120.0, 16.0, 90.0, 60.0, 2.1, 1.5),
                Solid::building(2620.0, 420.0, 340.0, 400.0),
                Solid::crane(3050.0, 340.0, 120.0, 16.0, 0.0, 80.0, 2.2, 0.0),
                Solid::building(3240.0, 280.0, 310.0, 540.0),
            ],
            spikes: vec![
                Spike { x: 1430.0, y: 440.0, w: 64.0, h: 20.0 },
                Spike { x: 2760.0, y: 400.0, w: 64.0, h: 20.0 },
            ],
            bounces: vec![Bounce { x: 1600.0, y: 444.0, w: 56.0, h: 16.0, squash: 0.0 }],
            shards: vec![
                Shard { x: 625.0, y: 400.0, collected: false },
                Shard { x: 1005.0, y: 260.0, collected: false },
                Shard { x: 1920.0, y: 290.0, collected: false },
                Shard { x: 2300.0, y: 250.0, collected: false },
                Shard { x: 3110.0, y: 220.0, collected: false },
            ],
            crystals: vec![
                Crystal { x: 1180.0, y: 360.0, respawn: 0.0 },
                Crystal { x: 2120.0, y: 310.0, respawn: 0.0 },
                Crystal { x: 2540.0, y: 330.0, respawn: 0.0 },
            ],
            checkpoints: vec![Checkpoint { x: 1320.0, y: 460.0, active: false }, Checkpoint { x: 2680.0, y: 420.0, active: false }],
            police: vec![],
            friends: vec![],
            intro_lines: &[("tri d.", "almost morning. almost there.")],
        },
        _ => Level {
            name,
            world_w: 3750.0,
            spawn: (70.0, 560.0 - PLAYER_H),
            goal: (3560.0, 220.0),
            solids: vec![
                Solid::building(0.0, 560.0, 400.0, 260.0),
                Solid::crane(560.0, 490.0, 130.0, 16.0, 100.0, -40.0, 2.1, 0.0),
                Solid::building(920.0, 440.0, 540.0, 380.0),
                Solid::building(1600.0, 240.0, 44.0, 300.0),
                Solid::building(1800.0, 160.0, 44.0, 360.0),
                Solid::building(1844.0, 440.0, 520.0, 380.0),
                Solid::crane(2530.0, 380.0, 130.0, 16.0, 100.0, 0.0, 2.2, 0.6),
                Solid::crane(2870.0, 320.0, 130.0, 16.0, 0.0, 100.0, 2.2, 1.3),
                Solid::building(3170.0, 340.0, 220.0, 480.0),
                Solid::building(3440.0, 220.0, 310.0, 600.0),
            ],
            spikes: vec![
                Spike { x: 1080.0, y: 420.0, w: 64.0, h: 20.0 },
                Spike { x: 2000.0, y: 420.0, w: 80.0, h: 20.0 },
                Spike { x: 3220.0, y: 320.0, w: 64.0, h: 20.0 },
            ],
            bounces: vec![
                Bounce { x: 320.0, y: 544.0, w: 56.0, h: 16.0, squash: 0.0 },
                Bounce { x: 1380.0, y: 424.0, w: 56.0, h: 16.0, squash: 0.0 },
                Bounce { x: 2280.0, y: 424.0, w: 56.0, h: 16.0, squash: 0.0 },
                Bounce { x: 3320.0, y: 324.0, w: 56.0, h: 16.0, squash: 0.0 },
            ],
            shards: vec![
                Shard { x: 625.0, y: 410.0, collected: false },
                Shard { x: 1200.0, y: 340.0, collected: false },
                Shard { x: 1720.0, y: 260.0, collected: false },
                Shard { x: 2595.0, y: 290.0, collected: false },
                Shard { x: 2935.0, y: 200.0, collected: false },
                Shard { x: 3280.0, y: 210.0, collected: false },
            ],
            crystals: vec![
                Crystal { x: 1510.0, y: 320.0, respawn: 0.0 },
                Crystal { x: 2440.0, y: 300.0, respawn: 0.0 },
                Crystal { x: 3080.0, y: 230.0, respawn: 0.0 },
            ],
            checkpoints: vec![
                Checkpoint { x: 980.0, y: 440.0, active: false },
                Checkpoint { x: 1910.0, y: 440.0, active: false },
            ],
            police: vec![Police::new(2060.0, 2240.0, 440.0, 90.0)],
            friends: vec![Friend {
                name: "mika",
                x: 3490.0,
                y: 220.0 - 38.0,
                color: rgb(62, 118, 178),
                facing: -1.0,
                talked: false,
                lines: &[
                    ("mika", "you actually made it up here, idiot."),
                    ("tri d.", "did you bring the melonpan?"),
                    ("mika", "yeah. two of them. and coffee."),
                    ("tri d.", "...maybe living far from home isn't so bad."),
                ],
            }],
            intro_lines: &[],
        },
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    MainMenu,
    Lore,
    FreeLy,
    LevelSelect,
    Settings,
    Playing,
    Paused,
    StageClear,
    AllClear,
}

const FPS_CAPS: [u32; 6] = [30, 60, 120, 144, 240, 0];

#[derive(Clone, Copy)]
struct GameSettings {
    fps_cap_idx: usize,
    vsync: bool,
    show_fps: bool,
    screen_shake: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        GameSettings { fps_cap_idx: 1, vsync: false, show_fps: true, screen_shake: true }
    }
}

impl GameSettings {
    fn fps_cap(&self) -> u32 {
        FPS_CAPS[self.fps_cap_idx]
    }
}

#[derive(Clone, Copy, Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
    pub jump_pressed: bool,
    pub dash_pressed: bool,
}

struct Player {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    on_ground: bool,
    wall_dir: i32,
    coyote: f32,
    wall_coyote: f32,
    last_wall_dir: i32,
    jump_buffer: f32,
    facing: f32,
    can_dash: bool,
    dash_timer: f32,
    dash_cd: f32,
    dash_dir: f32,
    sx: f32,
    sy: f32,
    skew: f32,
}

impl Player {
    fn new(spawn: (f32, f32)) -> Player {
        Player {
            x: spawn.0,
            y: spawn.1,
            vx: 0.0,
            vy: 0.0,
            on_ground: false,
            wall_dir: 0,
            coyote: 0.0,
            wall_coyote: 0.0,
            last_wall_dir: 0,
            jump_buffer: 0.0,
            facing: 1.0,
            can_dash: true,
            dash_timer: 0.0,
            dash_cd: 0.0,
            dash_dir: 1.0,
            sx: 1.0,
            sy: 1.0,
            skew: 0.0,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct StageRecord {
    cleared: bool,
    best_time: f32,
    best_shards: usize,
}

pub struct Game {
    pub fb: Framebuffer,
    freely: FreeLy,
    screen: Screen,
    prev_screen: Screen,
    menu_idx: usize,
    settings: GameSettings,
    records: [StageRecord; STAGE_COUNT],
    stage: usize,
    level: Level,
    bg: StageBg,
    spawn: (f32, f32),
    player: Player,
    prev_pos: (f32, f32),
    alpha: f32,
    acc: f32,
    time: f32,
    stage_time: f32,
    deaths: u32,
    camera: f32,
    cam_look: f32,
    shake: f32,
    particles: Vec<Particle>,
    ghosts: Vec<Ghost>,
    sky: Vec<u32>,
    backend: &'static str,
    fps: f32,
    frame_ms: f32,
    rng: u32,
    hitstop: f32,
    dialogue: Vec<(&'static str, &'static str)>,
    dlg_idx: usize,
    quit_requested: bool,
}

impl Game {
    pub fn new(w: usize, h: usize) -> Game {
        let level = build_level(0);
        let bg = stage_bg(0);
        let spawn = level.spawn;
        let sky = build_sky(h.max(1), bg);
        Game {
            fb: Framebuffer::new(w, h),
            freely: FreeLy::new(),
            screen: Screen::MainMenu,
            prev_screen: Screen::MainMenu,
            menu_idx: 0,
            settings: GameSettings::default(),
            records: [StageRecord::default(); STAGE_COUNT],
            stage: 0,
            level,
            bg,
            spawn,
            player: Player::new(spawn),
            prev_pos: spawn,
            alpha: 0.0,
            acc: 0.0,
            time: 0.0,
            stage_time: 0.0,
            deaths: 0,
            camera: 0.0,
            cam_look: 0.0,
            shake: 0.0,
            particles: Vec::with_capacity(128),
            ghosts: Vec::with_capacity(16),
            sky,
            backend: "cpu",
            fps: 60.0,
            frame_ms: 16.6,
            rng: 0xC0DE_CAFE,
            hitstop: 0.0,
            dialogue: Vec::new(),
            dlg_idx: 0,
            quit_requested: false,
        }
    }

    fn rand_f(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x as f32) / (u32::MAX as f32)
    }

    fn emit(&mut self, x: f32, y: f32, count: usize, speed: f32, color: u32, life: f32, size: f32) {
        for _ in 0..count {
            let ang = self.rand_f() * std::f32::consts::TAU;
            let spd = speed * (0.3 + self.rand_f() * 0.9);
            let psize = size * (0.7 + self.rand_f() * 0.6);
            self.particles.push(Particle {
                x,
                y,
                vx: ang.cos() * spd,
                vy: ang.sin() * spd - speed * 0.25,
                life,
                max_life: life,
                size: psize,
                color,
            });
        }
    }

    pub fn load_stage(&mut self, idx: usize) {
        self.stage = idx.min(STAGE_COUNT - 1);
        self.level = build_level(self.stage);
        self.bg = stage_bg(self.stage);
        self.sky = build_sky(self.fb.h.max(1), self.bg);
        self.spawn = self.level.spawn;
        self.player = Player::new(self.spawn);
        self.prev_pos = self.spawn;
        self.alpha = 0.0;
        self.acc = 0.0;
        self.stage_time = 0.0;
        self.camera = 0.0;
        self.cam_look = 0.0;
        self.shake = 0.0;
        self.hitstop = 0.0;
        self.screen = Screen::Playing;
        self.particles.clear();
        self.ghosts.clear();
        self.dialogue = self.level.intro_lines.to_vec();
        self.dlg_idx = 0;
    }

    pub fn restart(&mut self) {
        self.load_stage(self.stage);
    }

    fn die(&mut self) {
        let px = self.player.x + PLAYER_W * 0.5;
        let py = self.player.y + PLAYER_H * 0.5;
        self.emit(px, py, 16, 260.0, INK, 0.42, 4.5);
        self.emit(px, py, 8, 200.0, RED, 0.36, 3.5);
        self.deaths += 1;
        if self.settings.screen_shake {
            self.shake = 0.14;
        }
        self.hitstop = 0.04;
        self.player = Player::new(self.spawn);
        self.prev_pos = self.spawn;
        self.cam_look = 0.0;
        self.ghosts.clear();
    }

    fn collected_in_stage(&self) -> usize {
        self.level.shards.iter().filter(|s| s.collected).count()
    }

    fn advance(&mut self, dt: f32, input: Input) {
        let dt = dt.clamp(0.0, 0.1);
        if self.hitstop > 0.0 {
            self.hitstop = (self.hitstop - dt).max(0.0);
            return;
        }
        self.shake = (self.shake - dt).max(0.0);
        self.update_particles(dt);

        if self.screen != Screen::Playing || !self.dialogue.is_empty() {
            self.time += dt;
            return;
        }

        if input.jump_pressed {
            self.player.jump_buffer = JUMP_BUFFER;
        }
        self.prev_pos = (self.player.x, self.player.y);
        self.acc += dt;
        let mut steps = 0usize;
        let mut jump_p = input.jump_pressed;
        let mut dash_p = input.dash_pressed;
        while self.acc >= STEP && steps < 12 {
            let sub = Input { jump_pressed: jump_p, dash_pressed: dash_p, ..input };
            jump_p = false;
            dash_p = false;
            self.step(STEP, sub);
            self.acc -= STEP;
            steps += 1;
            if self.screen != Screen::Playing {
                break;
            }
        }
        if steps == 12 {
            self.acc = 0.0;
        }
        self.alpha = (self.acc / STEP).clamp(0.0, 1.0);
        let max_cam = (self.level.world_w - W as f32).max(0.0);
        let target_look = if self.player.vx.abs() > 40.0 {
            self.player.facing * 52.0
        } else {
            self.cam_look * 0.92
        };
        self.cam_look += (target_look - self.cam_look) * (1.0 - (-2.8 * dt).exp());
        let desired = (self.player.x + PLAYER_W * 0.5 + self.cam_look - W as f32 * 0.5).clamp(0.0, max_cam);
        let diff = desired - self.camera;
        if diff.abs() > 14.0 {
            self.camera += (diff - diff.signum() * 14.0) * (1.0 - (-6.8 * dt).exp());
        }
        self.camera = self.camera.clamp(0.0, max_cam);
    }

    fn update_particles(&mut self, dt: f32) {
        for p in &mut self.particles {
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            p.vy += 650.0 * dt;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
        for g in &mut self.ghosts {
            g.life -= dt;
        }
        self.ghosts.retain(|g| g.life > 0.0);
    }

    fn step(&mut self, dt: f32, input: Input) {
        self.time += dt;
        self.stage_time += dt;

        for s in &mut self.level.solids {
            s.update(self.time);
        }
        for b in &mut self.level.bounces {
            b.squash = (b.squash - dt * 6.0).max(0.0);
        }
        for c in &mut self.level.crystals {
            if c.respawn > 0.0 {
                c.respawn = (c.respawn - dt).max(0.0);
            }
        }

        // Carry player on moving cranes
        let px = self.player.x;
        let py = self.player.y;
        let mut carry_dx = 0.0f32;
        let mut carry_dy = 0.0f32;
        if self.player.on_ground {
            for s in &self.level.solids {
                if s.speed != 0.0
                    && px + PLAYER_W > s.x + 1.0
                    && px < s.x + s.w - 1.0
                    && ((py + PLAYER_H) - (s.y - s.dy)).abs() < 2.5
                {
                    carry_dx = s.dx;
                    carry_dy = s.dy;
                    break;
                }
            }
        }
        self.player.x += carry_dx;
        self.player.y += carry_dy;

        let dir = (input.right as i32 - input.left as i32) as f32;
        if dir != 0.0 {
            self.player.facing = dir;
        }

        // Squash/stretch & skew recovery
        let target_skew = (self.player.vx / RUN_SPEED).clamp(-1.0, 1.0) * 6.0;
        self.player.skew += (target_skew - self.player.skew) * (1.0 - (-16.0 * dt).exp());
        self.player.sx += (1.0 - self.player.sx) * (1.0 - (-16.0 * dt).exp());
        self.player.sy += (1.0 - self.player.sy) * (1.0 - (-16.0 * dt).exp());

        self.player.dash_cd = (self.player.dash_cd - dt).max(0.0);
        if input.dash_pressed && self.player.can_dash && self.player.dash_cd <= 0.0 && self.player.dash_timer <= 0.0 {
            self.player.can_dash = false;
            self.player.dash_timer = DASH_TIME;
            self.player.dash_cd = DASH_COOLDOWN;
            self.player.dash_dir = if dir != 0.0 { dir } else { self.player.facing };
            self.player.vx = self.player.dash_dir * DASH_SPEED;
            self.player.vy = 0.0;
            self.player.sx = 1.38;
            self.player.sy = 0.72;
            self.player.skew = self.player.dash_dir * 10.0;
            if self.settings.screen_shake {
                self.shake = 0.05;
            }
            let ex = self.player.x + PLAYER_W * 0.5;
            let ey = self.player.y + PLAYER_H * 0.5;
            self.emit(ex, ey, 8, 170.0, TEAL, 0.28, 3.8);
        }

        let p = &mut self.player;
        if input.jump_pressed {
            p.jump_buffer = JUMP_BUFFER;
        }
        p.jump_buffer = (p.jump_buffer - dt).max(0.0);
        p.coyote = if p.on_ground { COYOTE } else { (p.coyote - dt).max(0.0) };
        if p.wall_dir != 0 && !p.on_ground {
            p.wall_coyote = COYOTE;
            p.last_wall_dir = p.wall_dir;
        } else {
            p.wall_coyote = (p.wall_coyote - dt).max(0.0);
        }

        let mut jumped = false;
        let mut wall_jumped = false;
        if p.dash_timer > 0.0 {
            p.dash_timer -= dt;
            p.vx = p.dash_dir * DASH_SPEED;
            p.vy = 0.0;
            if p.dash_timer <= 0.0 {
                p.vx *= 0.45;
            }
            if ((p.dash_timer * 60.0) as i32) % 2 == 0 {
                self.ghosts.push(Ghost { x: p.x, y: p.y, life: 0.16, skew: p.skew });
            }
        } else {
            if dir != 0.0 {
                let accel = if p.on_ground { ACCEL_GROUND } else { ACCEL_AIR };
                p.vx += dir * accel * dt;
                if p.vx.abs() > RUN_SPEED {
                    let excess = p.vx.abs() - RUN_SPEED;
                    let decel = (excess * 10.0 * dt).min(excess);
                    p.vx -= p.vx.signum() * decel;
                }
            } else if p.on_ground {
                p.vx = 0.0;
            } else {
                let drag = AIR_DRAG * dt;
                p.vx = if p.vx.abs() <= drag { 0.0 } else { p.vx - p.vx.signum() * drag };
            }

            if p.jump_buffer > 0.0 && p.coyote > 0.0 {
                p.vy = JUMP_VEL;
                p.on_ground = false;
                p.coyote = 0.0;
                p.jump_buffer = 0.0;
                p.sx = 0.74;
                p.sy = 1.30;
                jumped = true;
            } else if p.jump_buffer > 0.0 && p.wall_coyote > 0.0 {
                let push = -p.last_wall_dir as f32;
                p.vx = push * WALL_JUMP_VX;
                p.vy = WALL_JUMP_VY;
                p.facing = push;
                p.wall_coyote = 0.0;
                p.jump_buffer = 0.0;
                p.sx = 0.72;
                p.sy = 1.32;
                wall_jumped = true;
            }

            if !input.jump && p.vy < -260.0 {
                p.vy += GRAVITY * 1.8 * dt;
            }
            p.vy = (p.vy + GRAVITY * dt).min(MAX_FALL);
            if p.wall_dir != 0 && !p.on_ground && p.vy > WALL_SLIDE_MAX && dir as i32 == p.wall_dir {
                p.vy = WALL_SLIDE_MAX;
            }
        }

        if jumped {
            let fx = self.player.x + PLAYER_W * 0.5;
            let fy = self.player.y + PLAYER_H;
            self.emit(fx, fy, 6, 110.0, self.bg.accent, 0.26, 3.5);
        } else if wall_jumped {
            let fx = if self.player.last_wall_dir > 0 { self.player.x + PLAYER_W } else { self.player.x };
            let fy = self.player.y + PLAYER_H * 0.5;
            self.emit(fx, fy, 7, 130.0, self.bg.accent, 0.26, 3.5);
        }

        // Move X
        let dx = self.player.vx * dt;
        self.player.x += dx;
        self.player.wall_dir = 0;
        for s in &self.level.solids {
            if s.overlaps(self.player.x, self.player.y, PLAYER_W, PLAYER_H) {
                if dx > 0.0 {
                    self.player.x = s.x - PLAYER_W;
                    self.player.wall_dir = 1;
                } else if dx < 0.0 {
                    self.player.x = s.x + s.w;
                    self.player.wall_dir = -1;
                }
                self.player.vx = 0.0;
                if self.player.dash_timer > 0.0 {
                    self.player.dash_timer = 0.0;
                }
            }
        }
        if self.player.wall_dir == 0 {
            for s in &self.level.solids {
                if self.player.y + PLAYER_H > s.y + 4.0 && self.player.y < s.y + s.h - 4.0 {
                    if ((self.player.x + PLAYER_W) - s.x).abs() < 1.5 {
                        self.player.wall_dir = 1;
                    } else if (self.player.x - (s.x + s.w)).abs() < 1.5 {
                        self.player.wall_dir = -1;
                    }
                }
            }
        }
        self.player.x = self.player.x.clamp(0.0, self.level.world_w - PLAYER_W);

        // Move Y
        let was_ground = self.player.on_ground;
        let prev_vy = self.player.vy;
        let dy = self.player.vy * dt;
        self.player.y += dy;
        self.player.on_ground = false;
        for s in &self.level.solids {
            if s.overlaps(self.player.x, self.player.y, PLAYER_W, PLAYER_H) {
                if dy > 0.0 {
                    self.player.y = s.y - PLAYER_H;
                    self.player.on_ground = true;
                } else if dy < 0.0 {
                    self.player.y = s.y + s.h;
                }
                self.player.vy = 0.0;
            }
        }
        if was_ground && !self.player.on_ground && self.player.vy >= 0.0 {
            if self.level.solids.iter().any(|s| {
                (self.player.x + PLAYER_W > s.x)
                    && (self.player.x < s.x + s.w)
                    && ((self.player.y + PLAYER_H) - s.y).abs() < 1.25
            }) {
                self.player.on_ground = true;
            }
        }
        if self.player.on_ground {
            self.player.can_dash = true;
            if !was_ground && prev_vy > 220.0 {
                self.player.sx = 1.28;
                self.player.sy = 0.76;
                let fx = self.player.x + PLAYER_W * 0.5;
                let fy = self.player.y + PLAYER_H;
                self.emit(fx, fy, 6, 120.0, self.bg.accent, 0.24, 3.0);
            }
        }

        // Enemies
        let mut caught = false;
        for cop in &mut self.level.police {
            cop.update(dt);
            if cop.catches(self.player.x, self.player.y, PLAYER_W, PLAYER_H) {
                caught = true;
            }
        }
        if caught {
            self.die();
            return;
        }

        // Bounce pads
        let mut bounced = None;
        for b in &mut self.level.bounces {
            if self.player.x + PLAYER_W > b.x
                && self.player.x < b.x + b.w
                && self.player.y + PLAYER_H > b.y - 4.0
                && self.player.y < b.y + b.h
                && self.player.vy >= -80.0
            {
                self.player.vy = BOUNCE_VEL;
                self.player.on_ground = false;
                self.player.can_dash = true;
                self.player.sx = 0.68;
                self.player.sy = 1.40;
                b.squash = 1.0;
                bounced = Some((b.x + b.w * 0.5, b.y));
            }
        }
        if let Some((bx, by)) = bounced {
            self.emit(bx, by, 10, 180.0, TEAL, 0.28, 3.5);
        }

        // Spikes / fall
        let hit_spike = self.level.spikes.iter().any(|sp| sp.overlaps_forgiving(self.player.x, self.player.y, PLAYER_W, PLAYER_H));
        if hit_spike || self.player.y > H as f32 + 200.0 {
            self.die();
            return;
        }

        // Shards
        let cx = self.player.x + PLAYER_W * 0.5;
        let cy = self.player.y + PLAYER_H * 0.5;
        let mut got_shard = None;
        for s in &mut self.level.shards {
            if !s.collected {
                let ddx = cx - s.x;
                let ddy = cy - s.y;
                if ddx * ddx + ddy * ddy < 28.0 * 28.0 {
                    s.collected = true;
                    got_shard = Some((s.x, s.y));
                }
            }
        }
        if let Some((sx, sy)) = got_shard {
            self.emit(sx, sy, 12, 200.0, AMBER, 0.34, 3.8);
        }

        // Dash crystals
        let mut got_crystal = None;
        for c in &mut self.level.crystals {
            if c.respawn <= 0.0 {
                let ddx = cx - c.x;
                let ddy = cy - c.y;
                if ddx * ddx + ddy * ddy < 28.0 * 28.0 {
                    c.respawn = 2.2;
                    self.player.can_dash = true;
                    got_crystal = Some((c.x, c.y));
                }
            }
        }
        if let Some((kx, ky)) = got_crystal {
            self.emit(kx, ky, 10, 180.0, TEAL, 0.30, 3.5);
        }

        // Checkpoints
        let mut got_cp = None;
        for cp in &mut self.level.checkpoints {
            if !cp.active && (cx - cp.x).abs() < 34.0 && (cy - (cp.y - 36.0)).abs() < 56.0 {
                cp.active = true;
                self.spawn = (cp.x - PLAYER_W * 0.5, cp.y - PLAYER_H);
                got_cp = Some((cp.x, cp.y - 44.0));
            }
        }
        if let Some((px, py)) = got_cp {
            self.emit(px, py, 14, 180.0, AMBER, 0.40, 3.8);
        }

        // Goal gate
        let (gx, gy) = self.level.goal;
        if (cx - gx).abs() < 42.0 && cy > gy - 104.0 && cy < gy + 12.0 {
            let collected = self.collected_in_stage();
            let rec = &mut self.records[self.stage];
            if !rec.cleared || self.stage_time < rec.best_time {
                rec.best_time = self.stage_time;
            }
            if collected > rec.best_shards {
                rec.best_shards = collected;
            }
            rec.cleared = true;
            self.emit(gx, gy - 44.0, 24, 260.0, AMBER, 0.60, 4.5);
            self.emit(gx, gy - 44.0, 12, 220.0, TEAL, 0.55, 4.0);
            self.screen = if self.stage + 1 < STAGE_COUNT { Screen::StageClear } else { Screen::AllClear };
            self.menu_idx = 0;
        }
    }

    pub fn frame(&mut self, win: &mut Window, dt: f32) -> bool {
        if !win.pump() {
            return false;
        }
        self.backend = win.backend_name();
        let dt_c = dt.clamp(0.0001, 0.1);
        self.fps += (1.0 / dt_c - self.fps) * 0.1;
        self.frame_ms += (dt_c * 1000.0 - self.frame_ms) * 0.1;

        if win.key_pressed(vk::F11) {
            let next = if win.mode() == WindowMode::Fullscreen { WindowMode::Windowed } else { WindowMode::Fullscreen };
            win.set_mode(next);
        }
        if win.key_pressed(vk::F10) {
            let next = if win.mode() == WindowMode::Borderless { WindowMode::Windowed } else { WindowMode::Borderless };
            win.set_mode(next);
        }
        if win.key_pressed(vk::F9) {
            win.set_maximized();
        }
        if win.key_pressed(vk::F8) {
            win.set_always_on_top(true);
        }

        let up = win.key_pressed(vk::UP) || win.key_pressed(vk::W);
        let down = win.key_pressed(vk::DOWN) || win.key_pressed(vk::S);
        let left = win.key_pressed(vk::LEFT) || win.key_pressed(vk::A);
        let right = win.key_pressed(vk::RIGHT) || win.key_pressed(vk::D);
        let ok = win.key_pressed(vk::ENTER) || win.key_pressed(vk::SPACE);
        let esc = win.key_pressed(vk::ESCAPE);
        let talk = win.key_pressed(vk::E);
        let (mx, my) = win.mouse_logical();
        let click = win.mouse_pressed(MouseButton::Left);

        match self.screen {
            Screen::MainMenu => {
                self.time += dt_c;
                let count = 5;
                if up { self.menu_idx = (self.menu_idx + count - 1) % count; }
                if down { self.menu_idx = (self.menu_idx + 1) % count; }
                let bx = (W as f32 - 280.0) * 0.5;
                for i in 0..count {
                    let by = 262.0 + i as f32 * 52.0;
                    if mx >= bx && mx <= bx + 280.0 && my >= by && my <= by + 40.0 {
                        self.menu_idx = i;
                        if click {
                            self.activate_main_menu();
                        }
                    }
                }
                // Bottom-right "game lore" button
                if (mx >= W as f32 - 150.0 && mx <= W as f32 - 20.0 && my >= H as f32 - 48.0 && my <= H as f32 - 14.0 && click)
                    || win.key_pressed(vk::G)
                {
                    self.screen = Screen::Lore;
                }
                if ok {
                    self.activate_main_menu();
                }
            }
            Screen::Lore => {
                self.time += dt_c;
                if esc || ok || click {
                    self.screen = Screen::MainMenu;
                }
            }
            Screen::FreeLy => {
                if esc {
                    self.screen = Screen::MainMenu;
                    self.menu_idx = 1;
                } else {
                    self.freely.update(win, dt_c, W as f32, H as f32);
                }
            }
            Screen::LevelSelect => {
                self.time += dt_c;
                if esc {
                    self.screen = self.prev_screen;
                    self.menu_idx = 0;
                } else {
                    if left { self.menu_idx = (self.menu_idx + STAGE_COUNT - 1) % STAGE_COUNT; }
                    if right { self.menu_idx = (self.menu_idx + 1) % STAGE_COUNT; }
                    if up { self.menu_idx = (self.menu_idx + STAGE_COUNT - 5) % STAGE_COUNT; }
                    if down { self.menu_idx = (self.menu_idx + 5) % STAGE_COUNT; }
                    for i in 0..STAGE_COUNT {
                        let col = i % 5;
                        let row = i / 5;
                        let cx = 140.0 + col as f32 * 204.0;
                        let cy = 200.0 + row as f32 * 165.0;
                        if mx >= cx && mx <= cx + 184.0 && my >= cy && my <= cy + 140.0 {
                            self.menu_idx = i;
                            if click {
                                self.load_stage(i);
                            }
                        }
                    }
                    if ok {
                        self.load_stage(self.menu_idx);
                    }
                }
            }
            Screen::Settings => {
                self.time += dt_c;
                let count = 6;
                if esc {
                    self.screen = self.prev_screen;
                    self.menu_idx = 0;
                } else {
                    if up { self.menu_idx = (self.menu_idx + count - 1) % count; }
                    if down { self.menu_idx = (self.menu_idx + 1) % count; }
                    let sx = (W as f32 - 480.0) * 0.5;
                    for i in 0..count {
                        let sy = 195.0 + i as f32 * 56.0;
                        if mx >= sx && mx <= sx + 480.0 && my >= sy && my <= sy + 44.0 {
                            self.menu_idx = i;
                            if click {
                                self.toggle_setting(win, i, 1);
                            }
                        }
                    }
                    if right || ok {
                        self.toggle_setting(win, self.menu_idx, 1);
                    } else if left {
                        self.toggle_setting(win, self.menu_idx, -1);
                    }
                }
            }
            Screen::Paused => {
                let count = 5;
                if esc {
                    self.screen = Screen::Playing;
                } else {
                    if up { self.menu_idx = (self.menu_idx + count - 1) % count; }
                    if down { self.menu_idx = (self.menu_idx + 1) % count; }
                    let bx = (W as f32 - 300.0) * 0.5;
                    for i in 0..count {
                        let by = 248.0 + i as f32 * 48.0;
                        if mx >= bx && mx <= bx + 300.0 && my >= by && my <= by + 38.0 {
                            self.menu_idx = i;
                            if click {
                                self.activate_pause_menu();
                            }
                        }
                    }
                    if ok {
                        self.activate_pause_menu();
                    }
                }
            }
            Screen::StageClear => {
                self.time += dt_c;
                self.update_particles(dt_c);
                if ok {
                    self.load_stage(self.stage + 1);
                } else if esc {
                    self.screen = Screen::MainMenu;
                    self.menu_idx = 0;
                }
            }
            Screen::AllClear => {
                self.time += dt_c;
                self.update_particles(dt_c);
                if ok {
                    self.deaths = 0;
                    self.load_stage(0);
                } else if esc {
                    self.screen = Screen::MainMenu;
                    self.menu_idx = 0;
                }
            }
            Screen::Playing => {
                if !self.dialogue.is_empty() {
                    self.time += dt_c;
                    if ok || talk || click {
                        self.dlg_idx += 1;
                        if self.dlg_idx >= self.dialogue.len() {
                            self.dialogue.clear();
                            self.dlg_idx = 0;
                        }
                    } else if esc {
                        self.dialogue.clear();
                        self.dlg_idx = 0;
                    }
                } else if esc {
                    self.screen = Screen::Paused;
                    self.menu_idx = 0;
                } else {
                    if win.key_pressed(vk::R) {
                        self.restart();
                    }
                    if talk {
                        for f in &mut self.level.friends {
                            let d = (f.x - self.player.x).abs();
                            let dy = (f.y - self.player.y).abs();
                            if d < 72.0 && dy < 48.0 {
                                f.talked = true;
                                self.dialogue = f.lines.to_vec();
                                self.dlg_idx = 0;
                                break;
                            }
                        }
                    }
                    let input = Input {
                        left: win.key_down(vk::A) || win.key_down(vk::LEFT),
                        right: win.key_down(vk::D) || win.key_down(vk::RIGHT),
                        jump: win.key_down(vk::SPACE) || win.key_down(vk::W) || win.key_down(vk::UP),
                        jump_pressed: win.key_pressed(vk::SPACE) || win.key_pressed(vk::W) || win.key_pressed(vk::UP),
                        dash_pressed: win.key_pressed(vk::SHIFT) || win.key_pressed(vk::X) || win.key_pressed(vk::Z),
                    };
                    self.advance(dt_c, input);
                }
            }
        }

        if self.quit_requested {
            return false;
        }
        self.render();
        true
    }

    fn activate_main_menu(&mut self) {
        match self.menu_idx {
            0 => self.load_stage(self.stage),
            1 => {
                self.screen = Screen::FreeLy;
            }
            2 => {
                self.prev_screen = Screen::MainMenu;
                self.screen = Screen::LevelSelect;
                self.menu_idx = self.stage;
            }
            3 => {
                self.prev_screen = Screen::MainMenu;
                self.screen = Screen::Settings;
                self.menu_idx = 0;
            }
            _ => self.quit_requested = true,
        }
    }

    fn activate_pause_menu(&mut self) {
        match self.menu_idx {
            0 => self.screen = Screen::Playing,
            1 => self.restart(),
            2 => {
                self.prev_screen = Screen::Paused;
                self.screen = Screen::LevelSelect;
                self.menu_idx = self.stage;
            }
            3 => {
                self.prev_screen = Screen::Paused;
                self.screen = Screen::Settings;
                self.menu_idx = 0;
            }
            _ => {
                self.screen = Screen::MainMenu;
                self.menu_idx = 0;
            }
        }
    }

    fn toggle_setting(&mut self, win: &mut Window, idx: usize, dir: i32) {
        match idx {
            0 => {
                let n = FPS_CAPS.len() as i32;
                self.settings.fps_cap_idx = ((self.settings.fps_cap_idx as i32 + dir).rem_euclid(n)) as usize;
            }
            1 => {
                self.settings.vsync = !self.settings.vsync;
                win.set_vsync(self.settings.vsync);
            }
            2 => self.settings.show_fps = !self.settings.show_fps,
            3 => self.settings.screen_shake = !self.settings.screen_shake,
            4 => {
                let next = match win.mode() {
                    WindowMode::Windowed => if dir > 0 { WindowMode::Borderless } else { WindowMode::Fullscreen },
                    WindowMode::Borderless => if dir > 0 { WindowMode::Fullscreen } else { WindowMode::Windowed },
                    WindowMode::Fullscreen => if dir > 0 { WindowMode::Windowed } else { WindowMode::Borderless },
                };
                win.set_mode(next);
            }
            _ => {
                self.screen = self.prev_screen;
                self.menu_idx = 0;
            }
        }
    }

    fn render_world(&mut self, cam: f32, shake_y: f32) {
        let fb = &mut self.fb;
        let fw = fb.w as i32;
        let fh = fb.h as i32;
        let bg = self.bg;

        // Per-stage unique sky background
        for (y, &c) in self.sky.iter().enumerate() {
            if y < fb.h {
                let row = y * fb.w;
                fb.px[row..row + fb.w].fill(c);
            }
        }

        // Stars for night stages
        if bg.stars {
            for i in 0..38 {
                let sx = (i * 97 + self.stage * 41) as i32 % fw;
                let sy = (i * 53 + 17) as i32 % (fh / 2);
                if ((self.time * 2.0 + i as f32).sin()) > -0.3 {
                    fb.fill_rect(sx, sy, 2, 2, PAPER);
                }
            }
        }

        // Subtle parallax city silhouettes per stage
        for i in 0..15 {
            let bx = i as f32 * 140.0 - (cam * 0.10) % 140.0 - 140.0;
            let bh = 140.0 + ((i * 53 + self.stage * 37) % 170) as f32;
            let bw = 92.0 + ((i * 29) % 44) as f32;
            fb.fill_rect(bx as i32, fh - bh as i32, bw as i32, bh as i32, bg.far);
        }
        for i in 0..11 {
            let bx = i as f32 * 190.0 - (cam * 0.22) % 190.0 - 190.0;
            let bh = 85.0 + ((i * 71 + self.stage * 19) % 120) as f32;
            let bw = 112.0 + ((i * 37) % 52) as f32;
            fb.fill_rect(bx as i32, fh - bh as i32, bw as i32, bh as i32, bg.near);
        }

        // Rain streaks for rainy stages
        if bg.rain {
            for i in 0..42 {
                let rx = ((i as f32 * 37.0 + self.time * 180.0) % fw as f32) as i32;
                let ry = ((i as f32 * 91.0 + self.time * 620.0) % fh as f32) as i32;
                fb.fill_rect_blend(rx, ry, 1, 14, rgba(255, 255, 255, 95));
            }
        }

        // Solids
        for s in &self.level.solids {
            let x = (s.x - cam).round() as i32;
            let y = (s.y + shake_y).round() as i32;
            let sw = s.w.round() as i32;
            let sh = s.h.round() as i32;
            if x + sw < -4 || x > fw + 4 { continue; }
            fb.fill_rect(x, y, sw, sh, INK);
            if s.speed != 0.0 {
                fb.fill_rect(x, y, sw, 3, bg.accent);
            } else {
                fb.fill_rect(x, y, sw, 2, INK_SOFT);
            }
        }

        // Bounce pads
        for b in &self.level.bounces {
            let x = (b.x - cam).round() as i32;
            let sq = (b.squash * 5.0).round() as i32;
            let y = (b.y + shake_y).round() as i32 + sq;
            fb.fill_rect(x, y, b.w.round() as i32, (b.h as i32 - sq / 2).max(5), INK);
            fb.fill_rect(x + 4, y + 2, b.w.round() as i32 - 8, 3, TEAL);
        }

        // Spikes
        for sp in &self.level.spikes {
            let count = (sp.w / 16.0).round().max(1.0) as i32;
            let tw = sp.w / count as f32;
            for i in 0..count {
                let x0 = sp.x + i as f32 * tw - cam;
                let x1 = x0 + tw;
                let xm = (x0 + x1) * 0.5;
                fb.fill_triangle(x0, sp.y + sp.h + shake_y, x1, sp.y + sp.h + shake_y, xm, sp.y + shake_y, INK);
            }
        }

        // Checkpoints
        for cp in &self.level.checkpoints {
            let x = (cp.x - cam).round() as i32;
            let y = (cp.y + shake_y).round() as i32;
            fb.fill_rect(x - 1, y - 52, 2, 52, INK);
            let flag_col = if cp.active { AMBER } else { MUTED };
            fb.fill_triangle((x + 1) as f32, (y - 52) as f32, (x + 1) as f32, (y - 36) as f32, (x + 22) as f32, (y - 44) as f32, flag_col);
        }

        // Goal gate
        let (gx, gy) = self.level.goal;
        let gpx = (gx - cam).round() as i32;
        let gpy = (gy + shake_y).round() as i32;
        let pulse = (self.time * 3.0).sin() * 0.5 + 0.5;
        fb.fill_rect_blend(gpx - 24, gpy - 88, 48, 88, rgba(224, 145, 36, (28.0 + pulse * 30.0) as u8));
        fb.fill_rect(gpx - 24, gpy - 88, 3, 88, INK);
        fb.fill_rect(gpx + 21, gpy - 88, 3, 88, INK);
        fb.fill_rect(gpx - 24, gpy - 91, 48, 3, INK);

        // Shards
        for (i, sh) in self.level.shards.iter().enumerate() {
            if sh.collected { continue; }
            let bob = (self.time * 3.2 + i as f32).sin() * 4.0;
            draw_diamond(fb, sh.x - cam, sh.y + bob + shake_y, 8.5, AMBER);
            draw_diamond(fb, sh.x - cam, sh.y + bob + shake_y, 4.0, PAPER);
        }

        // Dash crystals
        for (i, c) in self.level.crystals.iter().enumerate() {
            let bob = (self.time * 3.8 + i as f32 * 1.4).sin() * 3.0;
            let px = c.x - cam;
            let py = c.y + bob + shake_y;
            if c.respawn > 0.0 {
                fb.stroke_circle(px as i32, py as i32, 8, rgba(42, 157, 143, 110));
            } else {
                draw_diamond(fb, px, py, 9.5, TEAL);
                draw_diamond(fb, px, py, 4.5, PAPER);
            }
        }

        // Friends standing on rooftops (with cute lashes!)
        for f in &self.level.friends {
            let fx = (f.x - cam).round() as i32;
            let fy = (f.y + shake_y).round() as i32;
            fb.fill_rect(fx, fy, 24, 38, f.color);
            let ex = if f.facing >= 0.0 { fx + 15 } else { fx + 5 };
            fb.fill_rect(ex, fy + 10, 4, 4, PAPER);
            // Cute lash
            fb.fill_rect(ex + if f.facing >= 0.0 { 3 } else { -2 }, fy + 9, 3, 1, INK);
            let near = (f.x - self.player.x).abs() < 72.0 && (f.y - self.player.y).abs() < 48.0;
            if near && self.dialogue.is_empty() && self.screen == Screen::Playing {
                let prompt = format!("[e] {}", f.name);
                let pw = Framebuffer::text_width(&prompt, 1);
                fb.fill_rect_blend(fx + 12 - pw / 2 - 5, fy - 24, pw + 10, 16, rgba(20, 20, 24, 210));
                fb.draw_text(fx + 12 - pw / 2, fy - 19, 1, &prompt, PAPER);
            }
        }

        // Red 2D side-facing enemy with one mad black eye and NO mouth
        for cop in &self.level.police {
            let cx = (cop.x - cam).round() as i32;
            let cy = (cop.y + shake_y).round() as i32;
            let nw = 24;
            let nh = 38;
            fb.fill_rect(cx, cy, nw, nh, RED);
            let ex = if cop.dir >= 0.0 { cx + nw - 9 } else { cx + 4 };
            let ey = cy + 12;
            fb.fill_rect(ex, ey, 5, 5, INK);
            if cop.dir >= 0.0 {
                fb.thick_line(ex - 2, ey - 4, ex + 5, ey - 1, 2, INK);
            } else {
                fb.thick_line(ex + 6, ey - 4, ex - 1, ey - 1, 2, INK);
            }
        }

        // Dash ghosts (with skew!)
        for g in &self.ghosts {
            let gx = (g.x - cam).round() as i32;
            let gy = (g.y + shake_y).round() as i32;
            let a = ((g.life / 0.16) * 90.0).clamp(0.0, 255.0) as u8;
            draw_skewed_box(fb, gx, gy, PLAYER_W as i32, PLAYER_H as i32, g.skew, rgba(42, 157, 143, a), true);
        }

        // Tri D. with skew, squash & stretch, side-facing eye + cute LASHES (no white line!)
        let a = self.alpha;
        let rx = self.prev_pos.0 + (self.player.x - self.prev_pos.0) * a;
        let ry = self.prev_pos.1 + (self.player.y - self.prev_pos.1) * a;
        let pw = (PLAYER_W * self.player.sx).round() as i32;
        let ph = (PLAYER_H * self.player.sy).round() as i32;
        let px = (rx - cam + (PLAYER_W - pw as f32) * 0.5).round() as i32;
        let py = (ry + (PLAYER_H - ph as f32) + shake_y).round() as i32;
        let body_col = if self.player.dash_timer > 0.0 { TEAL } else { INK };
        draw_skewed_box(fb, px, py, pw, ph, self.player.skew, body_col, false);

        // Eye + crisp upward lashes at top shifted by skew
        let top_shift = self.player.skew.round() as i32;
        let eye_x = if self.player.facing >= 0.0 { px + pw - 8 + top_shift } else { px + 4 + top_shift };
        let eye_y = py + 9;
        fb.fill_rect(eye_x, eye_y, 4, 4, PAPER);
        // Lashes!
        if self.player.facing >= 0.0 {
            fb.fill_rect(eye_x + 1, eye_y - 2, 4, 2, INK);
            fb.fill_rect(eye_x + 4, eye_y - 3, 2, 2, INK);
            fb.fill_rect(eye_x + 5, eye_y - 1, 2, 1, PAPER);
        } else {
            fb.fill_rect(eye_x - 1, eye_y - 2, 4, 2, INK);
            fb.fill_rect(eye_x - 2, eye_y - 3, 2, 2, INK);
            fb.fill_rect(eye_x - 3, eye_y - 1, 2, 1, PAPER);
        }

        // Particles
        for p in &self.particles {
            let alpha = ((p.life / p.max_life).clamp(0.0, 1.0) * 255.0) as u8;
            let col = (p.color & 0x00FF_FFFF) | ((alpha as u32) << 24);
            let sz = p.size.max(2.0) as i32;
            fb.fill_rect_blend((p.x - cam) as i32 - sz / 2, (p.y + shake_y) as i32 - sz / 2, sz, sz, col);
        }
    }

    fn render(&mut self) {
        if self.screen == Screen::FreeLy {
            self.freely.render(&mut self.fb, self.settings.show_fps, self.fps, self.frame_ms, self.backend);
            return;
        }

        let shake_x = if self.shake > 0.0 && self.settings.screen_shake {
            (self.time * 90.0).sin() * self.shake * 30.0
        } else {
            0.0
        };
        let shake_y = if self.shake > 0.0 && self.settings.screen_shake {
            (self.time * 120.0).cos() * self.shake * 22.0
        } else {
            0.0
        };
        let collected_here = self.collected_in_stage();
        let cam = match self.screen {
            Screen::MainMenu | Screen::Lore | Screen::LevelSelect | Screen::Settings => (self.time * 32.0) % 1200.0,
            _ => self.camera - shake_x,
        };

        self.render_world(cam, shake_y);

        let fb = &mut self.fb;
        let fw = fb.w as i32;
        let fh = fb.h as i32;

        if self.settings.show_fps {
            let fps_s = format!("fps {}  {:.1}ms  {}", self.fps.round() as i32, self.frame_ms, self.backend);
            let tw = Framebuffer::text_width(&fps_s, 1);
            fb.fill_rect_blend(fw - tw - 32, 14, tw + 18, 20, rgba(16, 16, 20, 175));
            fb.draw_text(fw - tw - 23, 21, 1, &fps_s, PAPER);
        }

        match self.screen {
            Screen::FreeLy => {}
            Screen::MainMenu => {
                fb.fill_rect_blend(0, 0, fw, fh, rgba(16, 16, 20, 120));
                let title = "freetri";
                let tw = Framebuffer::text_width(title, 5);
                fb.draw_text((fw - tw) / 2, 108, 5, title, PAPER);
                let sub = "tri d.  -  21, from japan";
                let sw = Framebuffer::text_width(sub, 1);
                fb.draw_text((fw - sw) / 2, 176, 1, sub, rgb(225, 224, 218));

                let items = ["play story", "play free-ly", "levels", "settings", "quit"];
                let bx = (fw - 280) / 2;
                for (i, label) in items.iter().enumerate() {
                    let by = 262 + i as i32 * 52;
                    let active = i == self.menu_idx;
                    fb.fill_rect_blend(bx, by, 280, 40, if active { PAPER } else { rgba(20, 20, 24, 210) });
                    if active {
                        fb.fill_rect(bx, by, 4, 40, TEAL);
                    }
                    let lw = Framebuffer::text_width(label, 2);
                    fb.draw_text(bx + (280 - lw) / 2, by + 13, 2, label, if active { INK } else { PAPER });
                }

                // Bottom-right "game lore" button
                fb.fill_rect_blend(fw - 150, fh - 46, 130, 30, rgba(20, 20, 24, 215));
                fb.fill_rect(fw - 150, fh - 16, 130, 2, AMBER);
                let lt = "game lore";
                let ltw = Framebuffer::text_width(lt, 1);
                fb.draw_text(fw - 150 + (130 - ltw) / 2, fh - 34, 1, lt, PAPER);

                fb.draw_text(22, fh - 30, 1, "up/down select  enter confirm  g lore", rgb(225, 225, 220));
            }
            Screen::Lore => {
                fb.fill_rect_blend(0, 0, fw, fh, rgba(14, 14, 18, 232));
                let px = (fw - 720) / 2;
                let py = 96;
                fb.fill_rect(px, py, 720, 510, PAPER);
                fb.fill_rect(px, py, 720, 5, INK);
                fb.draw_text(px + 34, py + 28, 3, "game lore", INK);
                fb.draw_text(px + 34, py + 62, 1, "tri d.  -  age 21  -  from osaka, japan", RED);
                let lines = [
                    "tri moved out at 20 with one duffel bag, two instant noodles,",
                    "and a sketchbook full of terrible drawings of pigeons.",
                    "",
                    "she works late shifts at a quiet corner store where the",
                    "beeping scanner is the only thing that talks back to her.",
                    "every night at 2am she misses the last train on purpose,",
                    "climbs the fire escape, and runs across the empty rooftops.",
                    "",
                    "she says it's for cardio. mika knows it's because up there,",
                    "nobody asks what she's doing with her life.",
                    "",
                    "ren still owes her 500 yen. hana keeps losing her keys.",
                    "ken always brings two umbrellas except when it pours.",
                    "and tri? she's just trying to make it to sunrise with",
                    "her friends still laughing next to her.",
                    "",
                    "press enter, esc, or click anywhere to return.",
                ];
                for (i, line) in lines.iter().enumerate() {
                    fb.draw_text(px + 34, py + 104 + i as i32 * 22, 1, line, if i == lines.len() - 1 { MUTED } else { INK_SOFT });
                }
            }
            Screen::LevelSelect => {
                fb.fill_rect_blend(0, 0, fw, fh, rgba(16, 16, 20, 210));
                let title = "select stage";
                let tw = Framebuffer::text_width(title, 3);
                fb.draw_text((fw - tw) / 2, 92, 3, title, PAPER);
                for i in 0..STAGE_COUNT {
                    let col = (i % 5) as i32;
                    let row = (i / 5) as i32;
                    let cx = 140 + col * 204;
                    let cy = 200 + row * 165;
                    let active = i == self.menu_idx;
                    let rec = self.records[i];
                    fb.fill_rect_blend(cx, cy, 184, 140, if active { PAPER } else { rgba(22, 22, 28, 232) });
                    if rec.cleared {
                        fb.fill_rect(cx, cy, 184, 4, TEAL);
                    } else if active {
                        fb.fill_rect(cx, cy, 184, 4, AMBER);
                    }
                    let fg = if active { INK } else { PAPER };
                    let num = format!("{:02}", i + 1);
                    fb.draw_text(cx + 14, cy + 16, 3, &num, fg);
                    fb.draw_text(cx + 14, cy + 58, 1, STAGE_NAMES[i], fg);
                    let st = if rec.cleared {
                        format!("best {:.1}s  sh {}", rec.best_time, rec.best_shards)
                    } else {
                        "not cleared".to_string()
                    };
                    fb.draw_text(cx + 14, cy + 88, 1, &st, if rec.cleared { TEAL } else { MUTED });
                }
                let hint = "arrows move   enter play   esc back";
                let hw = Framebuffer::text_width(hint, 1);
                fb.draw_text((fw - hw) / 2, fh - 44, 1, hint, PAPER);
            }
            Screen::Settings => {
                fb.fill_rect_blend(0, 0, fw, fh, rgba(16, 16, 20, 210));
                let title = "settings";
                let tw = Framebuffer::text_width(title, 3);
                fb.draw_text((fw - tw) / 2, 100, 3, title, PAPER);
                let cap_str = if self.settings.fps_cap() == 0 {
                    "uncapped".to_string()
                } else {
                    format!("{} fps", self.settings.fps_cap())
                };
                let rows = [
                    ("fps cap", cap_str),
                    ("vsync", if self.settings.vsync { "on".into() } else { "off".into() }),
                    ("show fps", if self.settings.show_fps { "on".into() } else { "off".into() }),
                    ("screen shake", if self.settings.screen_shake { "on".into() } else { "off".into() }),
                    ("window mode", "f11 / enter".into()),
                    ("back", format!("[{}]", self.backend)),
                ];
                let sx = (fw - 480) / 2;
                for (i, (k, v)) in rows.iter().enumerate() {
                    let sy = 195 + i as i32 * 56;
                    let active = i == self.menu_idx;
                    fb.fill_rect_blend(sx, sy, 480, 44, if active { PAPER } else { rgba(22, 22, 28, 232) });
                    let fg = if active { INK } else { PAPER };
                    fb.draw_text(sx + 20, sy + 16, 1, k, fg);
                    let vw = Framebuffer::text_width(v, 1);
                    fb.draw_text(sx + 460 - vw, sy + 16, 1, v, if active { TEAL } else { AMBER });
                }
                let hint = "left/right or enter change   esc back";
                let hw = Framebuffer::text_width(hint, 1);
                fb.draw_text((fw - hw) / 2, fh - 44, 1, hint, PAPER);
            }
            Screen::Playing => {
                let fg = if self.bg.dark { PAPER } else { INK };
                let sub = if self.bg.dark { rgb(186, 190, 206) } else { INK_SOFT };
                fb.draw_text(24, 18, 2, "freetri", fg);
                let sl = format!("stage {:02}/{} - {}", self.stage + 1, STAGE_COUNT, self.level.name);
                fb.draw_text(24, 38, 1, &sl, sub);
                let dc = if self.player.can_dash { TEAL } else { MUTED };
                fb.fill_rect(24, 54, 8, 8, dc);
                fb.draw_text(38, 54, 1, if self.player.can_dash { "dash ready" } else { "dash" }, dc);

                let stats = format!(
                    "shards {}/{}   deaths {}   time {:.1}s",
                    collected_here,
                    self.level.shards.len(),
                    self.deaths,
                    self.stage_time,
                );
                let sw = Framebuffer::text_width(&stats, 1);
                fb.fill_rect_blend(fw - sw - 32, 40, sw + 18, 20, rgba(16, 16, 20, 175));
                fb.draw_text(fw - sw - 23, 47, 1, &stats, PAPER);

                if !self.dialogue.is_empty() {
                    let (speaker, text) = self.dialogue[self.dlg_idx];
                    let bw = 760;
                    let bh = 104;
                    let bx = (fw - bw) / 2;
                    let by = fh - bh - 26;
                    fb.fill_rect_blend(bx, by, bw, bh, rgba(16, 16, 22, 238));
                    fb.fill_rect(bx, by, bw, 3, if speaker == "tri d." { TEAL } else { AMBER });
                    fb.draw_text(bx + 24, by + 18, 2, speaker, if speaker == "tri d." { TEAL } else { AMBER });
                    fb.draw_text(bx + 24, by + 50, 1, text, PAPER);
                    let nxt = format!("space / enter  ({}/{})", self.dlg_idx + 1, self.dialogue.len());
                    let nw = Framebuffer::text_width(&nxt, 1);
                    fb.draw_text(bx + bw - nw - 20, by + bh - 20, 1, &nxt, MUTED);
                } else {
                    fb.draw_text(24, fh - 22, 1, "a d move  space jump  shift dash  e talk  r reset  esc pause", sub);
                }
            }
            Screen::Paused => {
                fb.fill_rect_blend(0, 0, fw, fh, rgba(10, 10, 14, 155));
                let cw = 360;
                let ch = 368;
                let cx = (fw - cw) / 2;
                let cy = (fh - ch) / 2;
                // Clean framed pause card
                fb.fill_rect(cx, cy, cw, ch, PAPER);
                fb.fill_rect(cx, cy, cw, 5, INK);
                fb.fill_rect(cx, cy + ch - 2, cw, 2, INK);
                fb.fill_rect(cx, cy, 2, ch, INK);
                fb.fill_rect(cx + cw - 2, cy, 2, ch, INK);

                let title = "paused";
                let tw = Framebuffer::text_width(title, 3);
                fb.draw_text(cx + (cw - tw) / 2, cy + 28, 3, title, INK);
                let sl = format!("stage {:02} - {}", self.stage + 1, self.level.name);
                let slw = Framebuffer::text_width(&sl, 1);
                fb.draw_text(cx + (cw - slw) / 2, cy + 62, 1, &sl, MUTED);
                fb.fill_rect(cx + 30, cy + 80, cw - 60, 1, rgb(208, 206, 200));

                let items = ["resume", "restart stage", "levels", "settings", "main menu"];
                for (i, label) in items.iter().enumerate() {
                    let by = cy + 98 + i as i32 * 48;
                    let active = i == self.menu_idx;
                    if active {
                        fb.fill_rect(cx + 30, by, cw - 60, 38, INK);
                        fb.draw_text(cx + 46, by + 13, 2, ">", TEAL);
                    }
                    let lw = Framebuffer::text_width(label, 2);
                    fb.draw_text(cx + (cw - lw) / 2, by + 12, 2, label, if active { PAPER } else { INK });
                }
            }
            Screen::StageClear | Screen::AllClear => {
                let bw = 460;
                let bh = 165;
                let bx = (fw - bw) / 2;
                let by = (fh - bh) / 2 - 20;
                fb.fill_rect_blend(bx, by, bw, bh, rgba(16, 16, 22, 240));
                fb.fill_rect(bx, by, bw, 4, TEAL);
                let title = if self.screen == Screen::StageClear { "stage cleared" } else { "all stages cleared" };
                let tw = Framebuffer::text_width(title, 2);
                fb.draw_text(bx + (bw - tw) / 2, by + 28, 2, title, PAPER);
                let stats = format!(
                    "shards {}/{}   deaths {}   time {:.1}s",
                    collected_here,
                    self.level.shards.len(),
                    self.deaths,
                    self.stage_time,
                );
                let sw = Framebuffer::text_width(&stats, 1);
                fb.draw_text(bx + (bw - sw) / 2, by + 72, 1, &stats, AMBER);
                let prompt = if self.screen == Screen::StageClear {
                    "space/enter next stage   esc menu"
                } else {
                    "space/enter play again   esc menu"
                };
                let pw = Framebuffer::text_width(prompt, 1);
                fb.draw_text(bx + (bw - pw) / 2, by + 114, 1, prompt, rgb(210, 210, 205));
            }
        }
    }
}

fn build_sky(h: usize, bg: StageBg) -> Vec<u32> {
    (0..h)
        .map(|y| lerp_color(bg.top, bg.bot, y as f32 / (h.max(2) - 1) as f32))
        .collect()
}

fn draw_diamond(fb: &mut Framebuffer, cx: f32, cy: f32, r: f32, color: u32) {
    fb.fill_triangle(cx, cy - r, cx + r, cy, cx - r, cy, color);
    fb.fill_triangle(cx, cy + r, cx + r, cy, cx - r, cy, color);
}

fn draw_skewed_box(fb: &mut Framebuffer, x: i32, y: i32, w: i32, h: i32, skew: f32, color: u32, blend: bool) {
    if h <= 0 || w <= 0 { return; }
    for row in 0..h {
        let t = 1.0 - row as f32 / h as f32;
        let ox = (skew * t).round() as i32;
        if blend {
            fb.fill_rect_blend(x + ox, y + row, w, 1, color);
        } else {
            fb.fill_rect(x + ox, y + row, w, 1, color);
        }
    }
}

pub fn window_options() -> WindowOptions {
    WindowOptions {
        width: W,
        height: H,
        mode: WindowMode::Windowed,
        resizable: true,
        maximized: false,
        always_on_top: false,
        present: PresentMode::Auto,
    }
}

pub fn run() {
    let mut win = Window::new("freetri", window_options());
    win.set_esc_quits(false);
    let mut game = Game::new(W, H);
    let mut last = std::time::Instant::now();
    let cap: usize = std::env::var("TINYTRI_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(usize::MAX);
    let mut frames = 0usize;
    loop {
        let start = std::time::Instant::now();
        let dt = (start - last).as_secs_f32().min(0.05);
        last = start;
        if !game.frame(&mut win, dt) {
            break;
        }
        win.present(&game.fb);
        frames += 1;
        if frames >= cap {
            break;
        }
        let fps_cap = game.settings.fps_cap();
        if fps_cap > 0 && !game.settings.vsync {
            crate::window::wait_frame(start, fps_cap as f32);
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub mod web {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        static APP: RefCell<Option<(Window, Game)>> = const { RefCell::new(None) };
    }

    #[no_mangle]
    pub extern "C" fn tt_freetri_frame(dt_ms: f32) -> i32 {
        APP.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                let mut win = Window::new("freetri", window_options());
                win.set_esc_quits(false);
                *slot = Some((win, Game::new(W, H)));
            }
            let (win, game) = slot.as_mut().unwrap();
            let dt = (dt_ms * 0.001).clamp(0.0, 0.05);
            if !game.frame(win, dt) {
                return 0;
            }
            win.present(&game.fb);
            1
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_lands_and_stays_on_ground() {
        let mut g = Game::new(W, H);
        g.load_stage(0);
        g.dialogue.clear();
        for _ in 0..300 {
            g.step(STEP, Input::default());
        }
        assert!(g.player.on_ground, "player should land");
        assert!((g.player.y - (560.0 - PLAYER_H)).abs() < 2.0, "y {}", g.player.y);
    }

    #[test]
    fn jump_lifts_off_ground() {
        let mut g = Game::new(W, H);
        g.load_stage(0);
        g.dialogue.clear();
        for _ in 0..120 {
            g.step(STEP, Input::default());
        }
        let start = g.player.y;
        let input = Input { jump: true, jump_pressed: true, ..Input::default() };
        g.step(STEP, input);
        assert!(g.player.vy < 0.0, "vy {}", g.player.vy);
        for _ in 0..20 {
            g.step(STEP, Input { jump: true, ..Input::default() });
        }
        assert!(g.player.y < start - 20.0, "player should rise");
    }

    #[test]
    fn grounded_at_sixty_hz_frames() {
        let mut g = Game::new(W, H);
        g.load_stage(0);
        g.dialogue.clear();
        for _ in 0..60 {
            g.advance(1.0 / 60.0, Input::default());
        }
        assert!(g.player.on_ground, "must still be grounded after multi-step frames");
        let start_y = g.player.y;
        g.advance(1.0 / 60.0, Input { jump: true, jump_pressed: true, ..Input::default() });
        for _ in 0..10 {
            g.advance(1.0 / 60.0, Input { jump: true, ..Input::default() });
        }
        assert!(g.player.y < start_y - 30.0, "jump must lift at 60hz, y {}", g.player.y);
    }

    #[test]
    fn release_stops_without_sliding() {
        let mut g = Game::new(W, H);
        g.load_stage(0);
        g.dialogue.clear();
        for _ in 0..30 {
            g.advance(1.0 / 60.0, Input::default());
        }
        for _ in 0..20 {
            g.advance(1.0 / 60.0, Input { right: true, ..Input::default() });
        }
        let release_x = g.player.x;
        for _ in 0..30 {
            g.advance(1.0 / 60.0, Input::default());
        }
        let drift = g.player.x - release_x;
        assert!(drift < 24.0, "drift after release {drift}");
        assert_eq!(g.player.vx, 0.0, "friction must stop the player");
    }

    #[test]
    fn dash_bursts_and_consumes_charge() {
        let mut g = Game::new(W, H);
        g.load_stage(0);
        g.dialogue.clear();
        for _ in 0..20 {
            g.step(STEP, Input::default());
        }
        let start_x = g.player.x;
        g.step(STEP, Input { right: true, jump: true, jump_pressed: true, ..Input::default() });
        g.step(STEP, Input { right: true, dash_pressed: true, ..Input::default() });
        assert!(!g.player.can_dash, "air dash should consume dash charge");
        for _ in 0..10 {
            g.step(STEP, Input { right: true, ..Input::default() });
        }
        assert!(g.player.x > start_x + 60.0, "dash should burst player forward");
    }

    #[test]
    fn ten_stages_load_and_goal_clears() {
        let mut g = Game::new(W, H);
        for i in 0..STAGE_COUNT {
            g.load_stage(i);
            let (gx, gy) = g.level.goal;
            g.player.x = gx - PLAYER_W * 0.5;
            g.player.y = gy - 40.0;
            g.step(STEP, Input::default());
            assert!(g.records[i].cleared, "stage {} should clear", i + 1);
            let expected = if i + 1 < STAGE_COUNT { Screen::StageClear } else { Screen::AllClear };
            assert!(g.screen == expected);
        }
    }

    #[test]
    fn police_patrol_moves_and_catches() {
        let mut g = Game::new(W, H);
        g.load_stage(7);
        let cop = g.level.police[0];
        let x0 = cop.x;
        g.step(STEP, Input::default());
        assert_ne!(g.level.police[0].x, x0, "police npc should patrol");
        g.player.x = g.level.police[0].x;
        g.player.y = g.level.police[0].y;
        g.step(STEP, Input::default());
        assert_eq!(g.deaths, 1, "police should catch player on contact");
    }
}
