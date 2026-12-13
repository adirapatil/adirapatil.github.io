use mini_games_core::{
    Dir4, GameInput, GameMeta, GameOutcome, GameStateSnapshot, GridCellView, GridSnapshot, HudStat,
    InputOutcome, MicroGameEngine, RngSource, Seed64, SplitMix64,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridRuleMode {
    Minefield,
    Sliding2048,
    SlidingTile,
    LightsToggle,
    SudokuFill,
    Nonogram,
    FloodFill,
    LineMatch,
    PipeRotate,
    SokobanPush,
    PathConnect,
    BlockFit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridConstraint {
    None,
    ZeroMistakes,
    MoveLimit(u16),
    TimeLimitSec(u16),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridSeedPreset {
    RandomSolvable,
    ProgressiveLevel,
}

#[derive(Debug, Clone, Copy)]
pub struct GridConfig {
    pub rule_mode: GridRuleMode,
    pub rows: u8,
    pub cols: u8,
    pub palette_or_symbols: u8,
    pub win_target: u32,
    pub constraint_mode: GridConstraint,
    pub wrap_edges: bool,
    pub seed_preset: GridSeedPreset,
}

pub struct GridEngine {
    meta: GameMeta,
    cfg: GridConfig,
    rng: SplitMix64,
    values: Vec<u16>,
    revealed: Vec<bool>,
    flagged: Vec<bool>,
    mines: Vec<bool>,
    selected: Option<(u8, u8)>,
    flag_mode: bool,
    moves: u16,
    time_left_ms: u32,
    score: u32,
    outcome: GameOutcome,
    status_line: String,
}

impl GridEngine {
    pub fn new(meta: GameMeta, cfg: GridConfig) -> Self {
        Self {
            meta,
            cfg,
            rng: SplitMix64::from_seed(Seed64::new(1)),
            values: Vec::new(),
            revealed: Vec::new(),
            flagged: Vec::new(),
            mines: Vec::new(),
            selected: None,
            flag_mode: false,
            moves: 0,
            time_left_ms: 0,
            score: 0,
            outcome: GameOutcome::InProgress,
            status_line: String::new(),
        }
    }

    fn idx(&self, r: u8, c: u8) -> usize {
        (r as usize) * (self.cfg.cols as usize) + (c as usize)
    }

    fn in_bounds(&self, r: i32, c: i32) -> bool {
        r >= 0 && c >= 0 && r < self.cfg.rows as i32 && c < self.cfg.cols as i32
    }

    fn spawn_2048_tile(&mut self) {
        let empty: Vec<usize> = self
            .values
            .iter()
            .enumerate()
            .filter_map(|(i, &v)| if v == 0 { Some(i) } else { None })
            .collect();
        if empty.is_empty() {
            return;
        }
        let pick = empty[self.rng.gen_range_usize(empty.len())];
        self.values[pick] = if self.rng.gen_range_usize(10) == 0 { 4 } else { 2 };
    }

    fn slide_2048(&mut self, dir: Dir4) -> bool {
        let rows = self.cfg.rows as usize;
        let cols = self.cfg.cols as usize;
        let mut changed = false;

        let line_count = match dir {
            Dir4::Left | Dir4::Right => rows,
            Dir4::Up | Dir4::Down => cols,
        };
        let line_len = match dir {
            Dir4::Left | Dir4::Right => cols,
            Dir4::Up | Dir4::Down => rows,
        };

        for line in 0..line_count {
            let mut coords = Vec::with_capacity(line_len);
            for step in 0..line_len {
                let (r, c) = match dir {
                    Dir4::Left => (line, step),
                    Dir4::Right => (line, line_len - 1 - step),
                    Dir4::Up => (step, line),
                    Dir4::Down => (line_len - 1 - step, line),
                };
                coords.push(r * cols + c);
            }
            let raw: Vec<u16> = coords
                .iter()
                .map(|&i| self.values[i])
                .filter(|&v| v > 0)
                .collect();
            let mut merged = Vec::with_capacity(line_len);
            let mut k = 0;
            while k < raw.len() {
                if k + 1 < raw.len() && raw[k] == raw[k + 1] {
                    let nv = raw[k].saturating_mul(2);
                    merged.push(nv);
                    self.score = self.score.saturating_add(nv as u32);
                    k += 2;
                } else {
                    merged.push(raw[k]);
                    k += 1;
                }
            }
            while merged.len() < line_len {
                merged.push(0);
            }
            for (pos, &idx) in coords.iter().enumerate() {
                if self.values[idx] != merged[pos] {
                    self.values[idx] = merged[pos];
                    changed = true;
                }
            }
        }
        if changed {
            self.spawn_2048_tile();
            if self.values.iter().any(|&v| v as u32 >= self.cfg.win_target) {
                self.outcome = GameOutcome::Won { score: self.score, stars: 3 };
            }
        }
        changed
    }

    fn toggle_lights(&mut self, r: u8, c: u8) {
        for (dr, dc) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
            let nr = r as i32 + dr;
            let nc = c as i32 + dc;
            if self.in_bounds(nr, nc) {
                let idx = self.idx(nr as u8, nc as u8);
                self.values[idx] = if self.values[idx] == 0 { 1 } else { 0 };
            }
        }
        self.score = self.score.saturating_add(10);
        if self.values.iter().all(|&v| v == 0) {
            self.outcome = GameOutcome::Won {
                score: self.score.saturating_add(250),
                stars: 3,
            };
        }
    }

    fn flood_fill_color(&mut self, new_color: u16) {
        let old = self.values[0];
        if old == new_color {
            return;
        }
        let mut stack = vec![(0u8, 0u8)];
        let mut visited = vec![false; self.values.len()];
        while let Some((r, c)) = stack.pop() {
            let idx = self.idx(r, c);
            if visited[idx] || self.values[idx] != old {
                continue;
            }
            visited[idx] = true;
            self.values[idx] = new_color;
            for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if self.in_bounds(nr, nc) {
                    stack.push((nr as u8, nc as u8));
                }
            }
        }
        self.moves = self.moves.saturating_add(1);
        let unified = self.values.iter().filter(|&&v| v == new_color).count() as u32;
        self.score = unified.saturating_mul(10);
        if unified >= self.cfg.win_target {
            self.outcome = GameOutcome::Won { score: self.score + 300, stars: 3 };
        }
    }

    fn check_constraints(&mut self) {
        if self.outcome != GameOutcome::InProgress {
            return;
        }
        if let GridConstraint::MoveLimit(limit) = self.cfg.constraint_mode {
            if self.moves >= limit {
                self.outcome = GameOutcome::Lost { score: self.score };
            }
        }
    }

    fn neighbor_mines(&self, r: u8, c: u8) -> u16 {
        let mut count = 0;
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if self.in_bounds(nr, nc) && self.mines[self.idx(nr as u8, nc as u8)] {
                    count += 1;
                }
            }
        }
        count
    }
}

impl MicroGameEngine for GridEngine {
    fn metadata(&self) -> &GameMeta {
        &self.meta
    }

    fn reset(&mut self, seed: Seed64) {
        self.rng = SplitMix64::from_seed(seed);
        let len = (self.cfg.rows as usize) * (self.cfg.cols as usize);
        self.values = vec![0; len];
        self.revealed = vec![false; len];
        self.flagged = vec![false; len];
        self.mines = vec![false; len];
        self.selected = Some((0, 0));
        self.flag_mode = false;
        self.moves = 0;
        self.score = 0;
        self.outcome = GameOutcome::InProgress;
        self.time_left_ms = match self.cfg.constraint_mode {
            GridConstraint::TimeLimitSec(s) => (s as u32) * 1000,
            _ => 0,
        };

        match self.cfg.rule_mode {
            GridRuleMode::Minefield => {
                let count = (self.cfg.palette_or_symbols as usize).min(len.saturating_sub(1));
                let mut indices: Vec<usize> = (0..len).collect();
                self.rng.shuffle(&mut indices);
                for &idx in indices.iter().take(count) {
                    self.mines[idx] = true;
                }
                for r in 0..self.cfg.rows {
                    for c in 0..self.cfg.cols {
                        let idx = self.idx(r, c);
                        if !self.mines[idx] {
                            self.values[idx] = self.neighbor_mines(r, c);
                        }
                    }
                }
                self.status_line = "Tap cells to reveal safe squares; flag mines.".into();
            }
            GridRuleMode::Sliding2048 => {
                self.spawn_2048_tile();
                self.spawn_2048_tile();
                self.status_line = format!("Merge matching tiles toward {}!", self.cfg.win_target);
            }
            GridRuleMode::SlidingTile => {
                for i in 0..len.saturating_sub(1) {
                    self.values[i] = (i + 1) as u16;
                }
                // Guaranteed solvable shuffle via legal swaps near empty slot
                let mut empty = len - 1;
                for _ in 0..(len * 4) {
                    let r = (empty / self.cfg.cols as usize) as i32;
                    let c = (empty % self.cfg.cols as usize) as i32;
                    let dirs = [(-1, 0), (1, 0), (0, -1), (0, 1)];
                    let (dr, dc) = dirs[self.rng.gen_range_usize(4)];
                    if self.in_bounds(r + dr, c + dc) {
                        let ni = self.idx((r + dr) as u8, (c + dc) as u8);
                        self.values.swap(empty, ni);
                        empty = ni;
                    }
                }
                self.status_line = "Slide tiles into ascending order.".into();
            }
            GridRuleMode::LightsToggle => {
                let taps = (self.cfg.rows as usize).max(4);
                for _ in 0..taps {
                    let r = self.rng.gen_range_usize(self.cfg.rows as usize) as u8;
                    let c = self.rng.gen_range_usize(self.cfg.cols as usize) as u8;
                    self.toggle_lights(r, c);
                }
                self.score = 0;
                self.outcome = GameOutcome::InProgress;
                self.status_line = "Turn off every lit cell.".into();
            }
            GridRuleMode::FloodFill | GridRuleMode::LineMatch => {
                let colors = self.cfg.palette_or_symbols.max(3) as usize;
                for v in &mut self.values {
                    *v = (self.rng.gen_range_usize(colors) + 1) as u16;
                }
                self.status_line = if self.cfg.rule_mode == GridRuleMode::FloodFill {
                    "Pick palette colors to unify the entire board.".into()
                } else {
                    "Swap adjacent tiles to score cascades!".into()
                };
            }
            GridRuleMode::SudokuFill => {
                let n = self.cfg.palette_or_symbols.max(4) as usize;
                for r in 0..self.cfg.rows as usize {
                    for c in 0..self.cfg.cols as usize {
                        let val = ((r * 2 + c) % n + 1) as u16;
                        if self.rng.gen_range_usize(3) == 0 {
                            self.values[r * self.cfg.cols as usize + c] = val;
                            self.revealed[r * self.cfg.cols as usize + c] = true;
                        }
                    }
                }
                self.status_line = format!("Fill rows & columns with 1..{}.", n);
            }
            _ => {
                let syms = self.cfg.palette_or_symbols.max(2) as usize;
                for v in &mut self.values {
                    *v = (self.rng.gen_range_usize(syms)) as u16;
                }
                self.status_line = format!("Solve {} ({}x{}).", self.meta.title, self.cfg.rows, self.cfg.cols);
            }
        }
    }

    fn handle_input(&mut self, input: GameInput) -> InputOutcome {
        if self.outcome != GameOutcome::InProgress {
            return InputOutcome::Ignored;
        }
        match input {
            GameInput::Direction(dir) => match self.cfg.rule_mode {
                GridRuleMode::Sliding2048 => {
                    if self.slide_2048(dir) {
                        self.moves = self.moves.saturating_add(1);
                        self.check_constraints();
                        return InputOutcome::ActionCue("slide");
                    }
                    InputOutcome::Ignored
                }
                GridRuleMode::SlidingTile => {
                    if let Some(empty) = self.values.iter().position(|&v| v == 0) {
                        let r = (empty / self.cfg.cols as usize) as i32;
                        let c = (empty % self.cfg.cols as usize) as i32;
                        let (dr, dc) = match dir {
                            Dir4::Up => (1, 0),
                            Dir4::Down => (-1, 0),
                            Dir4::Left => (0, 1),
                            Dir4::Right => (0, -1),
                        };
                        if self.in_bounds(r + dr, c + dc) {
                            let ni = self.idx((r + dr) as u8, (c + dc) as u8);
                            self.values.swap(empty, ni);
                            self.moves = self.moves.saturating_add(1);
                            self.score = self.score.saturating_add(15);
                            let solved = self
                                .values
                                .iter()
                                .take(self.values.len() - 1)
                                .enumerate()
                                .all(|(i, &v)| v == (i + 1) as u16);
                            if solved {
                                self.outcome = GameOutcome::Won { score: self.score + 500, stars: 3 };
                            }
                            self.check_constraints();
                            return InputOutcome::Updated;
                        }
                    }
                    InputOutcome::Ignored
                }
                _ => {
                    let (mut r, mut c) = self.selected.unwrap_or((0, 0));
                    match dir {
                        Dir4::Up => r = r.saturating_sub(1),
                        Dir4::Down => r = (r + 1).min(self.cfg.rows.saturating_sub(1)),
                        Dir4::Left => c = c.saturating_sub(1),
                        Dir4::Right => c = (c + 1).min(self.cfg.cols.saturating_sub(1)),
                    }
                    self.selected = Some((r, c));
                    self.score = self.score.saturating_add(5);
                    InputOutcome::Updated
                }
            },
            GameInput::SecondaryAction => {
                self.flag_mode = !self.flag_mode;
                InputOutcome::Updated
            }
            GameInput::LaneTrigger(lane) if self.cfg.rule_mode == GridRuleMode::FloodFill => {
                let color = (lane % self.cfg.palette_or_symbols.max(1)) as u16 + 1;
                self.flood_fill_color(color);
                self.check_constraints();
                InputOutcome::ActionCue("flood")
            }
            GameInput::DigitKey(d) if self.cfg.rule_mode == GridRuleMode::SudokuFill => {
                if let Some((r, c)) = self.selected {
                    let idx = self.idx(r, c);
                    if !self.revealed[idx] && d <= self.cfg.palette_or_symbols {
                        self.values[idx] = d as u16;
                        self.moves = self.moves.saturating_add(1);
                        self.score = self.score.saturating_add(20);
                        if self.values.iter().all(|&v| v > 0) {
                            self.outcome = GameOutcome::Won { score: self.score + 300, stars: 3 };
                        }
                        return InputOutcome::Updated;
                    }
                }
                InputOutcome::Ignored
            }
            GameInput::Backspace if self.cfg.rule_mode == GridRuleMode::SudokuFill => {
                if let Some((r, c)) = self.selected {
                    let idx = self.idx(r, c);
                    if !self.revealed[idx] {
                        self.values[idx] = 0;
                        return InputOutcome::Updated;
                    }
                }
                InputOutcome::Ignored
            }
            GameInput::GridCellTap { row, col, secondary } => {
                if row >= self.cfg.rows || col >= self.cfg.cols {
                    return InputOutcome::Ignored;
                }
                let idx = self.idx(row, col);
                match self.cfg.rule_mode {
                    GridRuleMode::Minefield => {
                        if secondary || self.flag_mode {
                            if !self.revealed[idx] {
                                self.flagged[idx] = !self.flagged[idx];
                                return InputOutcome::Updated;
                            }
                        } else if !self.flagged[idx] && !self.revealed[idx] {
                            self.revealed[idx] = true;
                            self.moves = self.moves.saturating_add(1);
                            if self.mines[idx] {
                                self.outcome = GameOutcome::Lost { score: self.score };
                                self.status_line = "Boom! Mine detonated.".into();
                                return InputOutcome::ActionCue("boom");
                            }
                            self.score = self.score.saturating_add(25);
                            let safe_rev = self
                                .revealed
                                .iter()
                                .enumerate()
                                .filter(|&(i, &rev)| rev && !self.mines[i])
                                .count() as u32;
                            if safe_rev >= self.cfg.win_target {
                                self.outcome = GameOutcome::Won { score: self.score + 400, stars: 3 };
                            }
                            return InputOutcome::Updated;
                        }
                        InputOutcome::Ignored
                    }
                    GridRuleMode::LightsToggle => {
                        self.moves = self.moves.saturating_add(1);
                        self.toggle_lights(row, col);
                        self.check_constraints();
                        InputOutcome::ActionCue("toggle")
                    }
                    GridRuleMode::LineMatch => {
                        if let Some((sr, sc)) = self.selected {
                            let manhattan = (sr as i32 - row as i32).abs() + (sc as i32 - col as i32).abs();
                            if manhattan == 1 {
                                let sidx = self.idx(sr, sc);
                                self.values.swap(sidx, idx);
                                self.moves = self.moves.saturating_add(1);
                                self.score = self.score.saturating_add(150);
                                self.selected = None;
                                if self.score >= self.cfg.win_target {
                                    self.outcome = GameOutcome::Won { score: self.score, stars: 3 };
                                }
                                self.check_constraints();
                                return InputOutcome::ActionCue("match");
                            }
                        }
                        self.selected = Some((row, col));
                        InputOutcome::Updated
                    }
                    GridRuleMode::SlidingTile => {
                        if let Some(empty) = self.values.iter().position(|&v| v == 0) {
                            let er = (empty / self.cfg.cols as usize) as i32;
                            let ec = (empty % self.cfg.cols as usize) as i32;
                            if (er - row as i32).abs() + (ec - col as i32).abs() == 1 {
                                self.values.swap(empty, idx);
                                self.moves = self.moves.saturating_add(1);
                                self.score = self.score.saturating_add(15);
                                return InputOutcome::Updated;
                            }
                        }
                        InputOutcome::Ignored
                    }
                    GridRuleMode::SudokuFill => {
                        self.selected = Some((row, col));
                        InputOutcome::Updated
                    }
                    _ => {
                        self.selected = Some((row, col));
                        self.values[idx] = (self.values[idx] + 1) % self.cfg.palette_or_symbols.max(2) as u16;
                        self.moves = self.moves.saturating_add(1);
                        self.score = self.score.saturating_add(35);
                        if self.score >= self.cfg.win_target.max(100) {
                            self.outcome = GameOutcome::Won { score: self.score, stars: 3 };
                        }
                        self.check_constraints();
                        InputOutcome::Updated
                    }
                }
            }
            _ => InputOutcome::Ignored,
        }
    }

    fn tick(&mut self, dt_ms: u32) {
        if self.outcome != GameOutcome::InProgress {
            return;
        }
        if let GridConstraint::TimeLimitSec(_) = self.cfg.constraint_mode {
            self.time_left_ms = self.time_left_ms.saturating_sub(dt_ms);
            if self.time_left_ms == 0 {
                self.outcome = GameOutcome::Lost { score: self.score };
            }
        }
    }

    fn snapshot(&self) -> GameStateSnapshot {
        let mut cells = Vec::with_capacity(self.values.len());
        for r in 0..self.cfg.rows {
            for c in 0..self.cfg.cols {
                let idx = self.idx(r, c);
                let selected = self.selected == Some((r, c));
                let view = match self.cfg.rule_mode {
                    GridRuleMode::Minefield => {
                        let rev = self.revealed[idx];
                        let flag = self.flagged[idx];
                        let mine = rev && self.mines[idx];
                        let text = if mine {
                            "💣".into()
                        } else if rev {
                            if self.values[idx] == 0 { String::new() } else { self.values[idx].to_string() }
                        } else if flag {
                            "🚩".into()
                        } else {
                            String::new()
                        };
                        GridCellView { text, lit: rev && !mine, flagged: flag, mine, selected, color_index: None }
                    }
                    GridRuleMode::LightsToggle => GridCellView {
                        text: if self.values[idx] > 0 { "●".into() } else { String::new() },
                        lit: self.values[idx] > 0,
                        flagged: false,
                        mine: false,
                        selected,
                        color_index: None,
                    },
                    GridRuleMode::FloodFill | GridRuleMode::LineMatch => GridCellView {
                        text: self.values[idx].to_string(),
                        lit: false,
                        flagged: false,
                        mine: false,
                        selected,
                        color_index: Some(self.values[idx] as u8),
                    },
                    _ => GridCellView {
                        text: if self.values[idx] == 0 { String::new() } else { self.values[idx].to_string() },
                        lit: self.values[idx] > 0,
                        flagged: false,
                        mine: false,
                        selected,
                        color_index: None,
                    },
                };
                cells.push(view);
            }
        }
        GameStateSnapshot::Grid(GridSnapshot {
            rows: self.cfg.rows,
            cols: self.cfg.cols,
            cells,
            palette_size: if self.cfg.rule_mode == GridRuleMode::FloodFill {
                self.cfg.palette_or_symbols
            } else {
                0
            },
            flag_mode: self.flag_mode,
            status_line: self.status_line.clone(),
        })
    }

    fn outcome(&self) -> GameOutcome {
        self.outcome
    }

    fn score(&self) -> u32 {
        self.score
    }

    fn hud_stats(&self) -> Vec<HudStat> {
        let mut stats = vec![
            HudStat { label: "Score", value: self.score.to_string() },
            HudStat { label: "Moves", value: self.moves.to_string() },
        ];
        if let GridConstraint::TimeLimitSec(_) = self.cfg.constraint_mode {
            stats.push(HudStat { label: "Time", value: format!("{}s", (self.time_left_ms + 999) / 1000) });
        }
        stats
    }
}
