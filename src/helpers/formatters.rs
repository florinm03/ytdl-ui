pub fn format_views(view_count: f64) -> String {
    if view_count >= 1_000_000_000.0 {
        let billions = view_count / 1_000_000_000.0;
        if billions >= 100.0 {
            format!("{:.0}B", billions)
        } else if billions >= 10.0 {
            format!("{:.1}B", billions)
        } else {
            format!("{:.1}B", billions)
        }
    } else if view_count >= 1_000_000.0 {
        let millions = view_count / 1_000_000.0;
        if millions >= 100.0 {
            format!("{:.0}M", millions)
        } else if millions >= 10.0 {
            format!("{:.1}M", millions)
        } else {
            format!("{:.1}M", millions)
        }
    } else if view_count >= 1_000.0 {
        let thousands = view_count / 1_000.0;
        if thousands >= 100.0 {
            format!("{:.0}K", thousands)
        } else if thousands >= 10.0 {
            format!("{:.1}K", thousands)
        } else {
            format!("{:.1}K", thousands)
        }
    } else {
        format!("{:.0}", view_count)
    }
}

pub fn format_duration(secs: u64) -> String {
    let hours = secs / 3600;
    let minutes = (secs % 3600) / 60;
    let seconds = secs % 60;

    if hours > 0 {
        format!("{}:{:02}:{:02}", hours, minutes, seconds)
    } else {
        format!("{}:{:02}", minutes, seconds)
    }
}
