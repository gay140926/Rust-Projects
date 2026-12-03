//! 绘图工具库（单文件）
//!
//! 用法：把 `main()` 里的内容换成你自己的逻辑即可。
//! 所有图形函数都在 `Canvas` 上，例如：
//!
//! ```ignore
//! let mut cv = Canvas::new(800, 600);
//! cv.clear(DARK);
//! cv.rect(10, 10, 100, 50, RED);
//! cv.circle(400, 300, 60, YELLOW);
//! cv.bar(30, 550, 30, 120.0, 200.0, 400, CYAN);



use font8x8::UnicodeFonts; 
use minifb::*;
use std::time::Duration;
use rand::prelude::*;
// ==================== 入口（在这里写你的逻辑） ====================

const W: usize = 1280;
const H: usize = 720;

fn main() {
    
    println!("帧率设置");
    println!("60帧");
    let mut btn = Button { x: 100, y: 300, w: 160, h: 48 };
    let mut start:i32 = 0;
    let mut btn2 = Button { x: 200, y: 400, w: 160, h: 48 };
    let mut btn3 = Button { x: 200, y: 400, w: 200, h: 48 };
    let mut btn4 = Button { x: 200, y: 400, w: 160, h: 48 };
    let mut prev_down = false;
    let mut times = 0;
    let mut last_milestone = 0;   // 已经处理过的 5 分里程碑
    let mut btn5 = Button { x: 400, y: 400, w: 160, h: 48 };
    let mut btn6 = Button { x: 400, y: 400, w: 160, h: 48 };
    let mut btn7 = Button { x: 400, y: 400, w: 160, h: 48 };
    let mut btn8 = Button { x: 400, y: 400, w: 160, h: 48 };
    let mut btn9 = Button { x: 300, y: 400, w: 160, h: 48 };
    let mut btn10 = Button { x: 400, y: 400, w: 160, h: 48 };
    let mut time = 0.0;
    let mut window = Window::new("AVC", W, H, WindowOptions::default())
        .expect("窗口创建失败");
   
    window.limit_update_rate(Some(Duration::from_micros(16600))); // 约 60 FPS
        window.set_background_color(30, 30, 40); 
        let mut rng = rand::rng(); 
        while window.is_open(){
        let (r1,r2) = window.get_mouse_pos(minifb::MouseMode::Clamp).unwrap() ;
        let mut cv = Canvas::new(W, H);
        cv.clear(DARK);
        cv.text(&format!("{}", times), 10, 10, 4, WHITE);
        let down = window.get_mouse_down(MouseButton::Left);
        // 这一帧是否刚刚松手（全局事实，所有按钮共用）
        let released = prev_down && !down;
        prev_down = down;
        //---底层---

        cv.grid(50, rgb(151, 0, 151));  
            //---层2---
        if start == 0{
            if btn3.show(&mut cv, &window, released,rgb(255, 0, 0), rgb(255, 128, 128), rgb(255, 255, 255), true,"START", rgb(0, 0, 0), 5){
                start = 1;
            }
        }
        else if start == 1{
         
        if btn.show(&mut cv, &window, released,rgb(255, 0, 0), rgb(255, 128, 128), rgb(255, 255, 255), true,"TEXT", rgb(31, 31, 31), 5){
            let asss = rng.random_range(0..4);
            if asss == 0{
            times += 1;
            btn.x = rng.random_range(0..(W as i32 - btn.w));
            btn.y = rng.random_range(0..(H as i32 - btn.h));
            btn2.x = rng.random_range(0..(W as i32 - btn2.w));
            btn2.y = rng.random_range(0..(H as i32 - btn2.h));
            btn4.x = rng.random_range(0..(W as i32 - btn4.w));
            btn4.y = rng.random_range(0..(H as i32 - btn4.h));
            btn5.x = rng.random_range(0..(W as i32 - btn5.w));
            btn5.y = rng.random_range(0..(H as i32 - btn5.h));
            btn6.x = rng.random_range(0..(W as i32 - btn6.w));
            btn6.y = rng.random_range(0..(H as i32 - btn6.h));
            btn7.x = rng.random_range(0..(W as i32 - btn7.w));
            btn7.y = rng.random_range(0..(H as i32 - btn7.h));
            btn8.x = rng.random_range(0..(W as i32 - btn8.w));
            btn8.y = rng.random_range(0..(H as i32 - btn8.h));
            btn9.x = rng.random_range(0..(W as i32 - btn9.w));
            btn9.y = rng.random_range(0..(H as i32 - btn9.h));
            btn10.x = rng.random_range(0..(W as i32 - btn10.w));
            btn10.y = rng.random_range(0..(H as i32 - btn10.h));
            }
            else{
                println!("被禁用")
            }
        }
        if btn5.show(&mut cv, &window, released,rgb(255, 0, 0), rgb(255, 128, 128), rgb(255, 255, 255), true,"TEXT", rgb(0, 0, 0), 5){
            times += 2;
            btn.x = rng.random_range(0..(W as i32 - btn.w));
            btn.y = rng.random_range(0..(H as i32 - btn.h));
            btn2.x = rng.random_range(0..(W as i32 - btn2.w));
            btn2.y = rng.random_range(0..(H as i32 - btn2.h));
            btn4.x = rng.random_range(0..(W as i32 - btn4.w));
            btn4.y = rng.random_range(0..(H as i32 - btn4.h));
            btn5.x = rng.random_range(0..(W as i32 - btn5.w));
            btn5.y = rng.random_range(0..(H as i32 - btn5.h));
           
           
        }
        if btn2.show(&mut cv, &window, released,rgb(255, 0, 0), rgb(255, 128, 128), rgb(255, 255, 255), true,"TEXT", rgb(0, 0, 0), 5){
            
        }
        if btn4.show(&mut cv, &window, released,rgb(255, 0, 0), rgb(255, 128, 128), rgb(255, 255, 255), true,"TEXT", rgb(0, 0, 0), 5){
           
        }
        if btn6.show(&mut cv, &window, released,rgb(255, 0, 0), rgb(255, 128, 128), rgb(255, 255, 255), true,"TEXT", rgb(0, 0, 0), 5){
            
        }
        
        if times > 0 && times / 5 > last_milestone {
            last_milestone = times / 5;
            start = 2;
        }
        time  += 1.0/60.0;
        cv.text("AVC", 100, 200, 6, WHITE);
        cv.text(&format!("Time: {}", time as i32), 100, 100, 6, WHITE);
    }
        
    else{
        let jxbnt = Button{x: 100, y: 300, w: 160, h: 48};
        if jxbnt.show(&mut cv, &window, released,rgb(255, 0, 0), rgb(255, 128, 128), rgb(255, 255, 255), true,"Next", rgb(0, 0, 0), 5){
            start = 1;
        }
        cv.text(&format!("继续/ {}", times), 100, 200, 6, WHITE);
    }
        // ---- 绘制 ----
             
        
        if down{
            let (mx, my) = window.get_mouse_pos(minifb::MouseMode::Clamp).unwrap();
            cv.circle(mx as i32, my as i32, 10, RED);
            }
        // ---- 提交帧----
        window.update_with_buffer(&cv.buf, W, H).unwrap();
    }}
    
//button


struct Button {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl Button {
    // 每帧调用一次。返回 true = 被点击
    fn show(&self, cv: &mut Canvas, window: &Window, released: bool, c1: u32, c2: u32, c3: u32, tbool: bool, text: &str, textc: u32, tsize: i32) -> bool {
        let (mx, my) = window
            .get_mouse_pos(MouseMode::Clamp)
            .map(|(x, y)| (x as i32, y as i32))
            .unwrap_or((-1, -1));
        let down = window.get_mouse_down(MouseButton::Left);

        let inside = mx >= self.x && mx < self.x + self.w
                  && my >= self.y && my < self.y + self.h;

        // 这一帧松手 + 鼠标在按钮内 = 点击
        let clicked = released && inside;

        // 画
        let c = if inside && down { c1 }
                else if inside   { c2 }
                else             { c3 };
        cv.rect(self.x, self.y, self.w, self.h, c);
        if tbool {
            cv.text(text, self.x + 10, self.y + 10, tsize, textc);
        }
        cv.rect_outline(self.x, self.y, self.w, self.h, 1, c3);

        clicked
    }
}
// ==================== 颜色 ====================


const fn rgb(r: u32, g: u32, b: u32) -> u32 {
    (r << 16) | (g << 8) | b
}

const BLACK: u32 = 0x000000;
const WHITE: u32 = 0xffffff;
const RED: u32 = 0xff0000;
const GREEN: u32 = 0x00ff00;
const BLUE: u32 = 0x0000ff;
const YELLOW: u32 = 0xffff00;
const CYAN: u32 = 0x00ffff;
const MAGENTA: u32 = 0xff00ff;
const ORANGE: u32 = 0xff8800;
const GRAY: u32 = 0x808080;
const DARK: u32 = 0x1e1e28;

/// 颜色线性插值，t 从 0.0 到 1.0
#[allow(dead_code)]
fn lerp_color(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let f = |shift: u32| {
        let ca = ((a >> shift) & 0xff) as f32;
        let cb = ((b >> shift) & 0xff) as f32;
        ((ca + (cb - ca) * t) as u32) & 0xff
    };
    (f(16) << 16) | (f(8) << 8) | f(0)
}

// ==================== 画布 ====================

struct Canvas {
    w: usize,
    h: usize,
    buf: Vec<u32>,
}

impl Canvas {
    fn glyph(&mut self, ch: char, x: i32, y: i32, scale: i32, c: u32) {
    use font8x8::UnicodeFonts;
    let Some(rows) = font8x8::BASIC_FONTS.get(ch) else { return };

    for (row, &bits) in rows.iter().enumerate() {   // ← &bits 解引用成 u8
        for col in 0..8 {
            if bits & (1 << col) != 0 {
                self.rect(
                    x + col * scale,
                    y + row as i32 * scale,
                    scale, scale, c,
                );
            }
        }
    }
    } 
    fn text(&mut self, s: &str, x: i32, y: i32, scale: i32, c: u32) -> i32 {
        let mut cx = x;
        for ch in s.chars() {
            self.glyph(ch, cx, y, scale, c);
            cx += 8 * scale;
        }
        cx
    }

    fn text_centered(&mut self, s: &str, x: i32, y: i32, w: i32, h: i32, scale: i32, c: u32) {
        let tw = s.chars().count() as i32 * 8 * scale;
        self.text(s, x + (w - tw)/2, y + (h - 8*scale)/2, scale, c);
    }
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            buf: vec![0; w * h],
        }
    }

    /// 整屏填充
    fn clear(&mut self, c: u32) {
        self.buf.fill(c);
    }

    /// 画一个点（负坐标和越界都安全）
    #[inline]
    fn px(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.buf[y as usize * self.w + x as usize] = c;
        }
    }

    /// 读一个像素，越界返回 0
    #[inline]
    #[allow(dead_code)]
    fn get(&self, x: i32, y: i32) -> u32 {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            self.buf[y as usize * self.w + x as usize]
        } else {
            0
        }
    }

    /// 半透明叠加，a 从 0（全透）到 255（不透明）
    #[allow(dead_code)]
    fn blend(&mut self, x: i32, y: i32, c: u32, a: u8) {
        if a == 0 {
            return;
        }
        if a == 255 {
            self.px(x, y, c);
            return;
        }
        let bg = self.get(x, y);
        let f = |s: u32, d: u32| ((s * a as u32 + d * (255 - a as u32)) / 255) & 0xff;
        let r = f((c >> 16) & 0xff, (bg >> 16) & 0xff);
        let g = f((c >> 8) & 0xff, (bg >> 8) & 0xff);
        let b = f(c & 0xff, bg & 0xff);
        self.px(x, y, (r << 16) | (g << 8) | b);
    }
}

// ---------------- 线与矩形 ----------------

impl Canvas {
    /// 水平线
    #[inline]
    #[allow(dead_code)]
    fn hline(&mut self, x0: i32, x1: i32, y: i32, c: u32) {
        if y < 0 || y as usize >= self.h {
            return;
        }
        let a = x0.max(0).min(self.w as i32 - 1);
        let b = x1.max(0).min(self.w as i32 - 1);
        if a > b {
            return;
        }
        let row = y as usize * self.w;
        for x in a..=b {
            self.buf[row + x as usize] = c;
        }
    }

    /// 垂直线
    #[inline]
    #[allow(dead_code)]
    fn vline(&mut self, x: i32, y0: i32, y1: i32, c: u32) {
        for y in y0.max(0)..=y1.min(self.h as i32 - 1) {
            self.px(x, y, c);
        }
    }

    /// 实心矩形
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let x0 = x.max(0) as usize;
        let y0 = y.max(0) as usize;
        let x1 = (x + w).clamp(0, self.w as i32) as usize;
        let y1 = (y + h).clamp(0, self.h as i32) as usize;
        for yy in y0..y1 {
            let row = yy * self.w;
            for xx in x0..x1 {
                self.buf[row + xx] = c;
            }
        }
    }

    /// 空心矩形（描边），t 为边框粗细
    #[allow(dead_code)]
    fn rect_outline(&mut self, x: i32, y: i32, w: i32, h: i32, t: i32, c: u32) {
        self.rect(x, y, w, t, c);
        self.rect(x, y + h - t, w, t, c);
        self.rect(x, y + t, t, h - 2 * t, c);
        self.rect(x + w - t, y + t, t, h - 2 * t, c);
    }

    /// 垂直渐变矩形
    #[allow(dead_code)]
    fn rect_gradient_v(&mut self, x: i32, y: i32, w: i32, h: i32, top: u32, bottom: u32) {
        if h <= 0 {
            return;
        }
        for i in 0..h {
            let t = i as f32 / (h - 1).max(1) as f32;
            self.rect(x, y + i, w, 1, lerp_color(top, bottom, t));
        }
    }

    /// Bresenham 直线
    #[allow(dead_code)]
    fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) {
        let (mut x0, mut y0) = (x0, y0);
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.px(x0, y0, c);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    /// 虚线
    #[allow(dead_code)]
    fn line_dashed(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, dash: i32, gap: i32, c: u32) {
        let dx = (x1 - x0) as f32;
        let dy = (y1 - y0) as f32;
        let len = (dx * dx + dy * dy).sqrt() as i32;
        if len == 0 {
            return;
        }
        let mut i = 0;
        while i < len {
            let b = (i + dash).min(len);
            let p = |d: i32| {
                (
                    x0 + (dx * d as f32 / len as f32) as i32,
                    y0 + (dy * d as f32 / len as f32) as i32,
                )
            };
            let (ax, ay) = p(i);
            let (bx, by) = p(b);
            self.line(ax, ay, bx, by, c);
            i += dash + gap;
        }
    }
}

// ---------------- 圆与椭圆 ----------------

impl Canvas {
    /// 实心圆（中点圆算法）
    fn circle(&mut self, cx: i32, cy: i32, r: i32, c: u32) {
        if r < 0 {
            return;
        }
        let (mut x, mut y, mut err) = (r, 0, 1 - r);
        while x >= y {
            self.hline(cx - x, cx + x, cy + y, c);
            self.hline(cx - x, cx + x, cy - y, c);
            self.hline(cx - y, cx + y, cy + x, c);
            self.hline(cx - y, cx + y, cy - x, c);
            y += 1;
            if err < 0 {
                err += 2 * y + 1;
            } else {
                x -= 1;
                err += 2 * (y - x) + 1;
            }
        }
    }

    /// 空心圆，t 为环宽
    #[allow(dead_code)]
    fn circle_outline(&mut self, cx: i32, cy: i32, r: i32, t: i32, c: u32) {
        for i in 0..t.max(1) {
            self.circle_ring(cx, cy, r - i, c);
        }
    }

    #[allow(dead_code)]
    fn circle_ring(&mut self, cx: i32, cy: i32, r: i32, c: u32) {
        if r < 0 {
            return;
        }
        let (mut x, mut y, mut err) = (r, 0, 1 - r);
        while x >= y {
            self.px(cx + x, cy + y, c);
            self.px(cx - x, cy + y, c);
            self.px(cx + x, cy - y, c);
            self.px(cx - x, cy - y, c);
            self.px(cx + y, cy + x, c);
            self.px(cx - y, cy + x, c);
            self.px(cx + y, cy - x, c);
            self.px(cx - y, cy - x, c);
            y += 1;
            if err < 0 {
                err += 2 * y + 1;
            } else {
                x -= 1;
                err += 2 * (y - x) + 1;
            }
        }
    }

    /// 实心椭圆
    #[allow(dead_code)]
    fn ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32, c: u32) {
        if rx <= 0 || ry <= 0 {
            return;
        }
        for dy in -ry..=ry {
            let t = 1.0 - (dy as f32 / ry as f32).powi(2);
            if t < 0.0 {
                continue;
            }
            let dx = (rx as f32 * t.sqrt()) as i32;
            self.hline(cx - dx, cx + dx, cy + dy, c);
        }
    }
}

// ---------------- 多边形 ----------------

impl Canvas {
    /// 多边形边线
    #[allow(dead_code)]
    fn polygon(&mut self, pts: &[(i32, i32)], c: u32) {
        if pts.len() < 2 {
            return;
        }
        for i in 0..pts.len() {
            let (x0, y0) = pts[i];
            let (x1, y1) = pts[(i + 1) % pts.len()];
            self.line(x0, y0, x1, y1, c);
        }
    }

    /// 实心多边形（扫描线填充，支持凹多边形）
    #[allow(dead_code)]
    fn polygon_fill(&mut self, pts: &[(i32, i32)], c: u32) {
        if pts.len() < 3 {
            return;
        }
        let ymin = pts.iter().map(|p| p.1).min().unwrap().max(0);
        let ymax = pts.iter().map(|p| p.1).max().unwrap().min(self.h as i32 - 1);

        for y in ymin..=ymax {
            let mut xs: Vec<i32> = Vec::new();
            for i in 0..pts.len() {
                let (x0, y0) = pts[i];
                let (x1, y1) = pts[(i + 1) % pts.len()];
                if (y0 <= y && y1 > y) || (y1 <= y && y0 > y) {
                    let t = (y - y0) as f32 / (y1 - y0) as f32;
                    xs.push(x0 + ((x1 - x0) as f32 * t) as i32);
                }
            }
            xs.sort_unstable();
            for pair in xs.chunks(2) {
                if pair.len() == 2 {
                    self.hline(pair[0], pair[1], y, c);
                }
            }
        }
    }

    /// 实心三角形
    #[allow(dead_code)]
    fn triangle(&mut self, p0: (i32, i32), p1: (i32, i32), p2: (i32, i32), c: u32) {
        self.polygon_fill(&[p0, p1, p2], c);
    }
}

// ---------------- 数字（内嵌 3x5 字模，零依赖） ----------------

const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111], // 0
    [0b010, 0b110, 0b010, 0b010, 0b111], // 1
    [0b111, 0b001, 0b111, 0b100, 0b111], // 2
    [0b111, 0b001, 0b111, 0b001, 0b111], // 3
    [0b101, 0b101, 0b111, 0b001, 0b001], // 4
    [0b111, 0b100, 0b111, 0b001, 0b111], // 5
    [0b111, 0b100, 0b111, 0b101, 0b111], // 6
    [0b111, 0b001, 0b010, 0b010, 0b010], // 7
    [0b111, 0b101, 0b111, 0b101, 0b111], // 8
    [0b111, 0b101, 0b111, 0b001, 0b111], // 9
];

impl Canvas {
    /// 画一个数字，scale 为放大倍数
    #[allow(dead_code)]
    fn digit(&mut self, d: u32, x: i32, y: i32, scale: i32, c: u32) {
        if d > 9 {
            return;
        }
        for (row, bits) in DIGITS[d as usize].iter().enumerate() {
            for col in 0..3 {
                if bits & (1 << (2 - col)) != 0 {
                    self.rect(x + col * scale, y + row as i32 * scale, scale, scale, c);
                }
            }
        }
    }

    /// 画一个整数（自动处理负号）
    #[allow(dead_code)]
    fn number(&mut self, n: i64, x: i32, y: i32, scale: i32, c: u32) {
        let mut cx = x;
        for ch in n.to_string().chars() {
            if ch == '-' {
                self.rect(cx, y + 2 * scale, 2 * scale, scale, c);
            } else if let Some(d) = ch.to_digit(10) {
                self.digit(d, cx, y, scale, c);
            }
            cx += 4 * scale;
        }
    }

    /// 数字串的像素宽度
    #[allow(dead_code)]
    fn number_width(n: i64, scale: i32) -> i32 {
        n.to_string().len() as i32 * 4 * scale
    }
}

// ---------------- 实用图形 ----------------

impl Canvas {
    /// 竖直柱状条：v 为当前值，max 为满值，从 y_base 向上生长
    #[allow(dead_code)]
    fn bar(&mut self, x: i32, y_base: i32, w: i32, v: f32, max: f32, area_h: i32, c: u32) {
        let h = ((v / max) * area_h as f32).clamp(0.0, area_h as f32) as i32;
        self.rect(x, y_base - h, w, h, c);
    }

    /// 网格线
    #[allow(dead_code)]
    fn grid(&mut self, step: i32, c: u32) {
        let step = step.max(1) as usize;
        for x in (0..self.w).step_by(step) {
            self.vline(x as i32, 0, self.h as i32 - 1, c);
        }
        for y in (0..self.h).step_by(step) {
            self.hline(0, self.w as i32 - 1, y as i32, c);
        }
    }

    /// 进度条，t 从 0.0 到 1.0
    #[allow(dead_code)]
    fn progress(&mut self, x: i32, y: i32, w: i32, h: i32, t: f32, bg: u32, fg: u32) {
        self.rect(x, y, w, h, bg);
        let fw = (t.clamp(0.0, 1.0) * w as f32) as i32;
        self.rect(x, y, fw, h, fg);
        self.rect_outline(x, y, w, h, 1, GRAY);
    }

    /// 折线
    #[allow(dead_code)]
    fn polyline(&mut self, pts: &[(i32, i32)], c: u32) {
        for seg in pts.windows(2) {
            self.line(seg[0].0, seg[0].1, seg[1].0, seg[1].1, c);
        }
    }
}
