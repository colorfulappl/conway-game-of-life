use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};
use rand::RngExt;

// ─── Constants ───────────────────────────────────────────────────────────────

const MIN_CELL_SIZE: f32 = 4.0;
const MAX_CELL_SIZE: f32 = 40.0;
const MIN_COLS: usize = 10;
const MAX_COLS: usize = 300;
const MIN_ROWS: usize = 10;
const MAX_ROWS: usize = 200;

// ─── Preset Patterns ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
enum Preset {
    Random,
    Glider,
    GliderGun,
    Pulsar,
    Blinker,
    Toad,
    Beacon,
    Pentadecathlon,
}

impl Preset {
    fn label(&self) -> &'static str {
        match self {
            Preset::Random => "Random",
            Preset::Glider => "Glider",
            Preset::GliderGun => "Gosper Glider Gun",
            Preset::Pulsar => "Pulsar",
            Preset::Blinker => "Blinker",
            Preset::Toad => "Toad",
            Preset::Beacon => "Beacon",
            Preset::Pentadecathlon => "Pentadecathlon",
        }
    }

    fn all() -> Vec<Preset> {
        vec![
            Preset::Random,
            Preset::Glider,
            Preset::GliderGun,
            Preset::Pulsar,
            Preset::Blinker,
            Preset::Toad,
            Preset::Beacon,
            Preset::Pentadecathlon,
        ]
    }
}

// ─── Color Theme ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
enum Theme {
    Classic,   // black bg, green cells
    Neon,      // dark bg, cyan cells
    Sunset,    // dark bg, orange/red cells
    Ocean,     // dark blue bg, light blue cells
    Monochrome,// dark bg, white cells
}

impl Theme {
    fn label(&self) -> &'static str {
        match self {
            Theme::Classic => "Classic",
            Theme::Neon => "Neon",
            Theme::Sunset => "Sunset",
            Theme::Ocean => "Ocean",
            Theme::Monochrome => "Monochrome",
        }
    }

    fn all() -> Vec<Theme> {
        vec![
            Theme::Classic,
            Theme::Neon,
            Theme::Sunset,
            Theme::Ocean,
            Theme::Monochrome,
        ]
    }

    fn bg_color(&self) -> Color32 {
        match self {
            Theme::Classic => Color32::from_rgb(10, 10, 10),
            Theme::Neon => Color32::from_rgb(5, 5, 20),
            Theme::Sunset => Color32::from_rgb(15, 5, 5),
            Theme::Ocean => Color32::from_rgb(5, 10, 25),
            Theme::Monochrome => Color32::from_rgb(15, 15, 15),
        }
    }

    fn cell_color(&self) -> Color32 {
        match self {
            Theme::Classic => Color32::from_rgb(0, 220, 80),
            Theme::Neon => Color32::from_rgb(0, 240, 255),
            Theme::Sunset => Color32::from_rgb(255, 100, 30),
            Theme::Ocean => Color32::from_rgb(80, 180, 255),
            Theme::Monochrome => Color32::from_rgb(230, 230, 230),
        }
    }

    fn cell_glow(&self) -> Color32 {
        match self {
            Theme::Classic => Color32::from_rgba_premultiplied(0, 180, 60, 60),
            Theme::Neon => Color32::from_rgba_premultiplied(0, 200, 220, 60),
            Theme::Sunset => Color32::from_rgba_premultiplied(220, 80, 20, 60),
            Theme::Ocean => Color32::from_rgba_premultiplied(60, 150, 220, 60),
            Theme::Monochrome => Color32::from_rgba_premultiplied(200, 200, 200, 60),
        }
    }

    fn grid_color(&self) -> Color32 {
        match self {
            Theme::Classic => Color32::from_rgba_premultiplied(0, 60, 20, 40),
            Theme::Neon => Color32::from_rgba_premultiplied(0, 40, 60, 40),
            Theme::Sunset => Color32::from_rgba_premultiplied(60, 20, 10, 40),
            Theme::Ocean => Color32::from_rgba_premultiplied(20, 40, 80, 40),
            Theme::Monochrome => Color32::from_rgba_premultiplied(50, 50, 50, 40),
        }
    }
}

// ─── Grid ────────────────────────────────────────────────────────────────────

struct Grid {
    cols: usize,
    rows: usize,
    cells: Vec<bool>,
    buffer: Vec<bool>,
}

impl Grid {
    fn new(cols: usize, rows: usize) -> Self {
        let size = cols * rows;
        Self {
            cols,
            rows,
            cells: vec![false; size],
            buffer: vec![false; size],
        }
    }

    fn idx(&self, col: usize, row: usize) -> usize {
        row * self.cols + col
    }

    fn get(&self, col: usize, row: usize) -> bool {
        self.cells[self.idx(col, row)]
    }

    fn set(&mut self, col: usize, row: usize, alive: bool) {
        let idx = self.idx(col, row);
        self.cells[idx] = alive;
    }

    fn toggle(&mut self, col: usize, row: usize) {
        let idx = self.idx(col, row);
        self.cells[idx] = !self.cells[idx];
    }

    fn clear(&mut self) {
        self.cells.fill(false);
    }

    fn count_alive(&self) -> usize {
        self.cells.iter().filter(|&&c| c).count()
    }

    fn neighbor_count(&self, col: usize, row: usize) -> u8 {
        let mut count = 0u8;
        let cols = self.cols as isize;
        let rows = self.rows as isize;
        let c = col as isize;
        let r = row as isize;
        for dr in -1..=1isize {
            for dc in -1..=1isize {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let nc = (c + dc).rem_euclid(cols) as usize;
                let nr = (r + dr).rem_euclid(rows) as usize;
                if self.get(nc, nr) {
                    count += 1;
                }
            }
        }
        count
    }

    fn step(&mut self) {
        for row in 0..self.rows {
            for col in 0..self.cols {
                let alive = self.get(col, row);
                let n = self.neighbor_count(col, row);
                let idx = self.idx(col, row);
                self.buffer[idx] = match (alive, n) {
                    (true, 2) | (true, 3) => true,
                    (false, 3) => true,
                    _ => false,
                };
            }
        }
        std::mem::swap(&mut self.cells, &mut self.buffer);
    }

    fn resize(&mut self, new_cols: usize, new_rows: usize) {
        let mut new_cells = vec![false; new_cols * new_rows];
        let copy_cols = self.cols.min(new_cols);
        let copy_rows = self.rows.min(new_rows);
        for row in 0..copy_rows {
            for col in 0..copy_cols {
                new_cells[row * new_cols + col] = self.get(col, row);
            }
        }
        self.cols = new_cols;
        self.rows = new_rows;
        self.cells = new_cells;
        self.buffer = vec![false; new_cols * new_rows];
    }

    // ── Preset loaders ──────────────────────────────────────────────────────

    fn load_random(&mut self, density: f32) {
        let mut rng = rand::rng();
        for cell in self.cells.iter_mut() {
            *cell = rng.random::<f32>() < density;
        }
    }

    fn place_pattern(&mut self, pattern: &[(isize, isize)], origin_col: isize, origin_row: isize) {
        for &(dc, dr) in pattern {
            let c = origin_col + dc;
            let r = origin_row + dr;
            if c >= 0 && r >= 0 && (c as usize) < self.cols && (r as usize) < self.rows {
                self.set(c as usize, r as usize, true);
            }
        }
    }

    fn load_preset(&mut self, preset: &Preset, density: f32) {
        self.clear();
        let cx = (self.cols / 2) as isize;
        let cy = (self.rows / 2) as isize;

        match preset {
            Preset::Random => self.load_random(density),

            Preset::Glider => {
                let pattern = [(1, 0), (2, 1), (0, 2), (1, 2), (2, 2)];
                self.place_pattern(&pattern, cx, cy);
            }

            Preset::GliderGun => {
                // Gosper Glider Gun (relative coords)
                let pattern: &[(isize, isize)] = &[
                    (0, 4), (0, 5), (1, 4), (1, 5),
                    (10, 4), (10, 5), (10, 6),
                    (11, 3), (11, 7),
                    (12, 2), (12, 8),
                    (13, 2), (13, 8),
                    (14, 5),
                    (15, 3), (15, 7),
                    (16, 4), (16, 5), (16, 6),
                    (17, 5),
                    (20, 2), (20, 3), (20, 4),
                    (21, 2), (21, 3), (21, 4),
                    (22, 1), (22, 5),
                    (24, 0), (24, 1), (24, 5), (24, 6),
                    (34, 2), (34, 3),
                    (35, 2), (35, 3),
                ];
                let ox = (self.cols as isize / 2) - 18;
                let oy = (self.rows as isize / 2) - 3;
                self.place_pattern(pattern, ox, oy);
            }

            Preset::Pulsar => {
                let offsets: &[isize] = &[-6, -1, 1, 6];
                let inner: &[isize] = &[-4, -3, -2, 2, 3, 4];
                for &r in offsets {
                    for &c in inner {
                        self.place_pattern(&[(c, r)], cx, cy);
                    }
                }
                for &c in offsets {
                    for &r in inner {
                        self.place_pattern(&[(c, r)], cx, cy);
                    }
                }
            }

            Preset::Blinker => {
                let pattern = [(-1, 0), (0, 0), (1, 0)];
                self.place_pattern(&pattern, cx, cy);
            }

            Preset::Toad => {
                let pattern = [(0, 0), (1, 0), (2, 0), (-1, 1), (0, 1), (1, 1)];
                self.place_pattern(&pattern, cx, cy);
            }

            Preset::Beacon => {
                let pattern = [
                    (0, 0), (1, 0),
                    (0, 1),
                    (3, 2), (3, 3),
                    (2, 3),
                ];
                self.place_pattern(&pattern, cx - 1, cy - 1);
            }

            Preset::Pentadecathlon => {
                let pattern: &[(isize, isize)] = &[
                    (0, -4), (0, -3),
                    (-1, -2), (1, -2),
                    (0, -1), (0, 0),
                    (0, 1), (0, 2),
                    (-1, 3), (1, 3),
                    (0, 4), (0, 5),
                ];
                self.place_pattern(pattern, cx, cy);
            }
        }
    }
}

// ─── App State ───────────────────────────────────────────────────────────────

struct GameOfLife {
    grid: Grid,
    running: bool,
    generation: u64,
    speed: f32,          // steps per second
    cell_size: f32,
    show_grid: bool,
    theme: Theme,
    selected_preset: Preset,
    density: f32,        // random fill density
    last_step_time: f64,
    // drag painting
    drag_state: Option<bool>, // Some(true) = painting alive, Some(false) = erasing
    // stats
    show_stats: bool,
    // viewport offset (pan)
    pan_offset: Vec2,
    is_panning: bool,
    last_pan_pos: Option<Pos2>,
}

impl Default for GameOfLife {
    fn default() -> Self {
        let cols = 80;
        let rows = 60;
        let mut grid = Grid::new(cols, rows);
        grid.load_random(0.3);
        Self {
            grid,
            running: false,
            generation: 0,
            speed: 10.0,
            cell_size: 10.0,
            show_grid: true,
            theme: Theme::Classic,
            selected_preset: Preset::Random,
            density: 0.30,
            last_step_time: 0.0,
            drag_state: None,
            show_stats: true,
            pan_offset: Vec2::ZERO,
            is_panning: false,
            last_pan_pos: None,
        }
    }
}

impl GameOfLife {
    fn apply_preset(&mut self) {
        self.grid.load_preset(&self.selected_preset, self.density);
        self.generation = 0;
    }

    fn reset(&mut self) {
        self.grid.clear();
        self.generation = 0;
        self.running = false;
        self.pan_offset = Vec2::ZERO;
    }
}

// ─── eframe App ──────────────────────────────────────────────────────────────

impl eframe::App for GameOfLife {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = ctx.input(|i| i.time);

        // ── Simulation step ─────────────────────────────────────────────────
        if self.running {
            let interval = 1.0 / self.speed as f64;
            if now - self.last_step_time >= interval {
                self.grid.step();
                self.generation += 1;
                self.last_step_time = now;
            }
            ctx.request_repaint();
        }

        // ── Keyboard shortcuts ──────────────────────────────────────────────
        ctx.input(|i| {
            if i.key_pressed(egui::Key::Space) {
                self.running = !self.running;
                if self.running {
                    self.last_step_time = now;
                }
            }
            if i.key_pressed(egui::Key::R) {
                self.apply_preset();
            }
            if i.key_pressed(egui::Key::C) {
                self.reset();
            }
            if i.key_pressed(egui::Key::ArrowRight) && !self.running {
                self.grid.step();
                self.generation += 1;
            }
        });

        // ── Side panel (controls) ────────────────────────────────────────────
        egui::SidePanel::left("controls")
            .resizable(false)
            .exact_width(220.0)
            .show(ctx, |ui| {
                self.draw_controls(ui, now);
            });

        // ── Central panel (grid) ─────────────────────────────────────────────
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(self.theme.bg_color()))
            .show(ctx, |ui| {
                self.draw_grid(ui);
            });
    }
}

impl GameOfLife {
    // ── Controls panel ──────────────────────────────────────────────────────

    fn draw_controls(&mut self, ui: &mut egui::Ui, now: f64) {
        ui.add_space(8.0);

        // Title
        ui.vertical_centered(|ui| {
            ui.heading(
                egui::RichText::new("Conway's Game of Life")
                    .size(16.0)
                    .strong(),
            );
            ui.label(
                egui::RichText::new("Cellular Automaton Simulator")
                    .size(11.0)
                    .weak(),
            );
        });

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);

        // ── Playback controls ────────────────────────────────────────────────
        ui.label(egui::RichText::new("▶  Simulation").strong());
        ui.add_space(4.0);

        ui.horizontal(|ui| {
            let play_label = if self.running { "⏸ Pause" } else { "▶ Play" };
            let play_btn = egui::Button::new(play_label)
                .min_size(Vec2::new(80.0, 28.0));
            if ui.add(play_btn).clicked() {
                self.running = !self.running;
                if self.running {
                    self.last_step_time = now;
                }
            }

            let step_btn = egui::Button::new("⏭ Step")
                .min_size(Vec2::new(70.0, 28.0));
            if ui.add(step_btn).on_hover_text("Advance one generation (→)").clicked() {
                if !self.running {
                    self.grid.step();
                    self.generation += 1;
                }
            }
        });

        ui.add_space(4.0);

        ui.label("Speed (steps/sec):");
        ui.add(
            egui::Slider::new(&mut self.speed, 1.0..=60.0)
                .logarithmic(true)
                .suffix(" /s"),
        );

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);

        // ── Grid settings ────────────────────────────────────────────────────
        ui.label(egui::RichText::new("⚙  Grid Settings").strong());
        ui.add_space(4.0);

        ui.label("Columns:");
        let mut cols = self.grid.cols;
        if ui
            .add(egui::Slider::new(&mut cols, MIN_COLS..=MAX_COLS))
            .changed()
        {
            self.grid.resize(cols, self.grid.rows);
            self.pan_offset = Vec2::ZERO;
        }

        ui.label("Rows:");
        let mut rows = self.grid.rows;
        if ui
            .add(egui::Slider::new(&mut rows, MIN_ROWS..=MAX_ROWS))
            .changed()
        {
            self.grid.resize(self.grid.cols, rows);
            self.pan_offset = Vec2::ZERO;
        }

        ui.label("Cell size (px):");
        ui.add(egui::Slider::new(&mut self.cell_size, MIN_CELL_SIZE..=MAX_CELL_SIZE).suffix(" px"));

        ui.add_space(4.0);
        ui.checkbox(&mut self.show_grid, "Show grid lines");

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);

        // ── Appearance ───────────────────────────────────────────────────────
        ui.label(egui::RichText::new("🎨  Appearance").strong());
        ui.add_space(4.0);

        egui::ComboBox::from_label("Theme")
            .selected_text(self.theme.label())
            .show_ui(ui, |ui| {
                for theme in Theme::all() {
                    let label = theme.label();
                    ui.selectable_value(&mut self.theme, theme, label);
                }
            });

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);

        // ── Presets ──────────────────────────────────────────────────────────
        ui.label(egui::RichText::new("🔬  Patterns").strong());
        ui.add_space(4.0);

        egui::ComboBox::from_label("Preset")
            .selected_text(self.selected_preset.label())
            .show_ui(ui, |ui| {
                for preset in Preset::all() {
                    let label = preset.label();
                    ui.selectable_value(&mut self.selected_preset, preset, label);
                }
            });

        if self.selected_preset == Preset::Random {
            ui.label("Fill density:");
            ui.add(
                egui::Slider::new(&mut self.density, 0.05..=0.80)
                    .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
            );
        }

        ui.add_space(4.0);

        ui.horizontal(|ui| {
            let load_btn = egui::Button::new("⟳ Load Pattern")
                .min_size(Vec2::new(120.0, 26.0));
            if ui.add(load_btn).on_hover_text("Load preset (R)").clicked() {
                self.apply_preset();
            }

            let clear_btn = egui::Button::new("✕ Clear")
                .min_size(Vec2::new(60.0, 26.0));
            if ui.add(clear_btn).on_hover_text("Clear grid (C)").clicked() {
                self.reset();
            }
        });

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(6.0);

        // ── Stats ────────────────────────────────────────────────────────────
        ui.checkbox(&mut self.show_stats, "Show statistics");

        if self.show_stats {
            ui.add_space(4.0);
            egui::Frame::new()
                .fill(ui.visuals().extreme_bg_color)
                .corner_radius(6.0)
                .inner_margin(egui::Margin::same(8))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(format!("Generation:  {}", self.generation))
                            .monospace(),
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "Alive cells: {}",
                            self.grid.count_alive()
                        ))
                        .monospace(),
                    );
                    ui.label(
                        egui::RichText::new(format!(
                            "Grid size:   {}×{}",
                            self.grid.cols, self.grid.rows
                        ))
                        .monospace(),
                    );
                    let status = if self.running { "▶ Running" } else { "⏸ Paused" };
                    ui.label(egui::RichText::new(format!("Status:      {status}")).monospace());
                });
        }

        // ── Keyboard hints ───────────────────────────────────────────────────
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);
        ui.label(egui::RichText::new("Keyboard Shortcuts").weak().size(11.0));
        ui.label(egui::RichText::new("Space  Play / Pause").weak().size(10.0).monospace());
        ui.label(egui::RichText::new("→      Step forward").weak().size(10.0).monospace());
        ui.label(egui::RichText::new("R      Reload pattern").weak().size(10.0).monospace());
        ui.label(egui::RichText::new("C      Clear grid").weak().size(10.0).monospace());
        ui.label(egui::RichText::new("Drag   Paint / erase").weak().size(10.0).monospace());
        ui.label(egui::RichText::new("MMB    Pan view").weak().size(10.0).monospace());
    }

    // ── Grid canvas ─────────────────────────────────────────────────────────

    fn draw_grid(&mut self, ui: &mut egui::Ui) {
        let available = ui.available_size();
        let (response, painter) =
            ui.allocate_painter(available, Sense::click_and_drag());

        let cs = self.cell_size;
        let grid_w = self.grid.cols as f32 * cs;
        let grid_h = self.grid.rows as f32 * cs;

        // Center the grid if it fits, otherwise allow panning
        let base_offset = Vec2::new(
            ((available.x - grid_w) / 2.0).max(0.0),
            ((available.y - grid_h) / 2.0).max(0.0),
        );
        let origin = response.rect.min + base_offset + self.pan_offset;

        // ── Middle-mouse / right-drag panning ────────────────────────────────
        let pointer = ui.input(|i| i.pointer.clone());
        if pointer.middle_down() || (pointer.secondary_down() && response.hovered()) {
            if let Some(pos) = pointer.interact_pos() {
                if let Some(last) = self.last_pan_pos {
                    self.pan_offset += pos - last;
                }
                self.last_pan_pos = Some(pos);
                self.is_panning = true;
            }
        } else {
            self.last_pan_pos = None;
            self.is_panning = false;
        }

        // ── Scroll-wheel zoom ────────────────────────────────────────────────
        let scroll_delta = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll_delta != 0.0 && response.hovered() {
            let factor = if scroll_delta > 0.0 { 1.1f32 } else { 1.0 / 1.1 };
            self.cell_size = (self.cell_size * factor).clamp(MIN_CELL_SIZE, MAX_CELL_SIZE);
        }

        // ── Left-drag: paint / erase cells ──────────────────────────────────
        if response.drag_started_by(egui::PointerButton::Primary) {
            if let Some(pos) = response.interact_pointer_pos() {
                let col = ((pos.x - origin.x) / cs).floor() as isize;
                let row = ((pos.y - origin.y) / cs).floor() as isize;
                if col >= 0
                    && row >= 0
                    && (col as usize) < self.grid.cols
                    && (row as usize) < self.grid.rows
                {
                    let alive = self.grid.get(col as usize, row as usize);
                    self.drag_state = Some(!alive);
                    self.grid.toggle(col as usize, row as usize);
                }
            }
        }

        if response.dragged_by(egui::PointerButton::Primary) {
            if let (Some(pos), Some(paint_alive)) =
                (response.interact_pointer_pos(), self.drag_state)
            {
                let col = ((pos.x - origin.x) / cs).floor() as isize;
                let row = ((pos.y - origin.y) / cs).floor() as isize;
                if col >= 0
                    && row >= 0
                    && (col as usize) < self.grid.cols
                    && (row as usize) < self.grid.rows
                {
                    self.grid.set(col as usize, row as usize, paint_alive);
                }
            }
        }

        if response.drag_stopped() {
            self.drag_state = None;
        }

        // ── Draw background ──────────────────────────────────────────────────
        painter.rect_filled(response.rect, 0.0, self.theme.bg_color());

        // ── Draw grid lines ──────────────────────────────────────────────────
        if self.show_grid && cs >= 6.0 {
            let grid_color = self.theme.grid_color();
            let stroke = Stroke::new(0.5, grid_color);

            let x0 = origin.x.max(response.rect.left());
            let x1 = (origin.x + grid_w).min(response.rect.right());
            let y0 = origin.y.max(response.rect.top());
            let y1 = (origin.y + grid_h).min(response.rect.bottom());

            // Vertical lines
            for c in 0..=self.grid.cols {
                let x = origin.x + c as f32 * cs;
                if x >= response.rect.left() && x <= response.rect.right() {
                    painter.line_segment(
                        [Pos2::new(x, y0), Pos2::new(x, y1)],
                        stroke,
                    );
                }
            }
            // Horizontal lines
            for r in 0..=self.grid.rows {
                let y = origin.y + r as f32 * cs;
                if y >= response.rect.top() && y <= response.rect.bottom() {
                    painter.line_segment(
                        [Pos2::new(x0, y), Pos2::new(x1, y)],
                        stroke,
                    );
                }
            }
        }

        // ── Draw cells ───────────────────────────────────────────────────────
        let cell_color = self.theme.cell_color();
        let glow_color = self.theme.cell_glow();
        let padding = if cs > 8.0 { 1.0 } else { 0.5 };
        let corner_radius = if cs > 8.0 { 2.0 } else { 0.5 };

        // Clip to visible area for performance
        let vis_col_start =
            (((response.rect.left() - origin.x) / cs).floor() as isize).max(0) as usize;
        let vis_col_end = (((response.rect.right() - origin.x) / cs).ceil() as usize)
            .min(self.grid.cols);
        let vis_row_start =
            (((response.rect.top() - origin.y) / cs).floor() as isize).max(0) as usize;
        let vis_row_end = (((response.rect.bottom() - origin.y) / cs).ceil() as usize)
            .min(self.grid.rows);

        for row in vis_row_start..vis_row_end {
            for col in vis_col_start..vis_col_end {
                if self.grid.get(col, row) {
                    let x = origin.x + col as f32 * cs + padding;
                    let y = origin.y + row as f32 * cs + padding;
                    let rect = Rect::from_min_size(
                        Pos2::new(x, y),
                        Vec2::splat(cs - padding * 2.0),
                    );

                    // Glow effect for larger cells
                    if cs >= 8.0 {
                        let glow_rect = rect.expand(2.0);
                        painter.rect_filled(glow_rect, corner_radius + 1.0, glow_color);
                    }

                    painter.rect_filled(rect, corner_radius, cell_color);
                }
            }
        }

        // ── Border around grid ───────────────────────────────────────────────
        let border_rect = Rect::from_min_size(origin, Vec2::new(grid_w, grid_h));
        painter.rect_stroke(
            border_rect,
            0.0,
            Stroke::new(1.0, self.theme.cell_color().gamma_multiply(0.4)),
            egui::StrokeKind::Outside,
        );

        // ── Cursor highlight ─────────────────────────────────────────────────
        if let Some(pos) = response.hover_pos() {
            let col = ((pos.x - origin.x) / cs).floor() as isize;
            let row = ((pos.y - origin.y) / cs).floor() as isize;
            if col >= 0
                && row >= 0
                && (col as usize) < self.grid.cols
                && (row as usize) < self.grid.rows
            {
                let hx = origin.x + col as f32 * cs;
                let hy = origin.y + row as f32 * cs;
                let hover_rect = Rect::from_min_size(Pos2::new(hx, hy), Vec2::splat(cs));
                painter.rect_stroke(
                    hover_rect,
                    corner_radius,
                    Stroke::new(1.5, self.theme.cell_color().gamma_multiply(0.7)),
                    egui::StrokeKind::Middle,
                );
            }
        }
    }
}

// ─── Entry point ─────────────────────────────────────────────────────────────

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Conway's Game of Life")
            .with_inner_size([1100.0, 720.0])
            .with_min_inner_size([700.0, 500.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Conway's Game of Life",
        options,
        Box::new(|cc| {
            // Use dark visuals as base
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            // Slightly larger default font
            let fonts = egui::FontDefinitions::default();
            cc.egui_ctx.set_fonts(fonts);
            let mut style = (*cc.egui_ctx.style()).clone();
            style.text_styles.insert(
                egui::TextStyle::Body,
                egui::FontId::new(13.0, egui::FontFamily::Proportional),
            );
            style.text_styles.insert(
                egui::TextStyle::Button,
                egui::FontId::new(13.0, egui::FontFamily::Proportional),
            );
            cc.egui_ctx.set_style(style);

            Ok(Box::new(GameOfLife::default()))
        }),
    )
}
