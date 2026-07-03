//! Table-building helpers wrapping `comfy-table`.

#![allow(dead_code)]

use comfy_table::{
    modifiers::UTF8_ROUND_CORNERS, presets::UTF8_FULL, Attribute, Cell, CellAlignment, Color,
    ContentArrangement, Table,
};

/// Build a styled table with a consistent visual theme.
pub struct TableBuilder {
    table: Table,
}

impl TableBuilder {
    /// Create a new table with styled headers and borders.
    pub fn new(headers: Vec<&str>) -> Self {
        let mut table = Table::new();
        table
            .load_preset(UTF8_FULL)
            .apply_modifier(UTF8_ROUND_CORNERS)
            .set_content_arrangement(ContentArrangement::Dynamic);

        let header_cells: Vec<Cell> = headers
            .iter()
            .map(|h| {
                Cell::new(*h)
                    .fg(Color::Cyan)
                    .add_attribute(Attribute::Bold)
                    .set_alignment(CellAlignment::Left)
            })
            .collect();

        table.set_header(header_cells);
        TableBuilder { table }
    }

    /// Add a plain row.
    pub fn add_row(&mut self, cells: Vec<impl ToString>) -> &mut Self {
        self.table
            .add_row(cells.iter().map(|c| Cell::new(c.to_string())));
        self
    }

    /// Add a row where the first cell is highlighted (e.g., port number).
    pub fn add_port_row(&mut self, port: u16, rest: Vec<impl ToString>) -> &mut Self {
        let mut row: Vec<Cell> = vec![Cell::new(port)
            .fg(Color::Yellow)
            .add_attribute(Attribute::Bold)];
        for c in rest {
            row.push(Cell::new(c.to_string()));
        }
        self.table.add_row(row);
        self
    }

    /// Add a row with a custom state cell (green for LISTEN, yellow otherwise).
    #[allow(clippy::too_many_arguments)]
    pub fn add_row_with_state(
        &mut self,
        port: u16,
        name: &str,
        pid: u32,
        user: &str,
        protocol: &str,
        state: &str,
        addr: &str,
    ) -> &mut Self {
        let state_cell = match state {
            "LISTEN" | "LISTENING" => Cell::new(state)
                .fg(Color::Green)
                .add_attribute(Attribute::Bold),
            "ESTABLISHED" => Cell::new(state).fg(Color::Blue),
            "TIME_WAIT" => Cell::new(state).fg(Color::Yellow),
            "CLOSE_WAIT" => Cell::new(state).fg(Color::Red),
            _ => Cell::new(state).fg(Color::DarkGrey),
        };

        self.table.add_row(vec![
            Cell::new(port)
                .fg(Color::Yellow)
                .add_attribute(Attribute::Bold),
            Cell::new(name)
                .fg(Color::White)
                .add_attribute(Attribute::Bold),
            Cell::new(pid),
            Cell::new(user).fg(Color::DarkGrey),
            Cell::new(protocol).fg(Color::Cyan),
            state_cell,
            Cell::new(addr).fg(Color::DarkGrey),
        ]);
        self
    }

    /// Render the table to a String.
    pub fn render(&self) -> String {
        self.table.to_string()
    }
}
