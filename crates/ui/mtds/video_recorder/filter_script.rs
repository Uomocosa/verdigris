#[cfg(test)]
use crate::testing;

#[cfg(test)]
pub fn filter_script(name: &str, actions: &[(f64, String)]) -> String {
    use std::fmt::Write as _;
    let font = "/usr/share/fonts/opentype/inter/Inter-Regular.otf";
    let mut parts: Vec<String> = vec![
        "[0:v]fps=25,scale=1280:800:force_original_aspect_ratio=decrease,pad=1280:800:(ow-iw)/2:(oh-ih)/2:black,setsar=1[a];[1:v]fps=25,scale=1280:800:force_original_aspect_ratio=decrease,pad=1280:800:(ow-iw)/2:(oh-ih)/2:black,setsar=1[b];[a][b]hstack=inputs=2[top]".to_owned(),
        "[top]pad=iw:ih+44:0:0:color=0x14181c[bar]".to_owned(),
    ];
    let mut chain = "[bar]".to_owned();
    let _ = write!(
        chain,
        "drawtext=fontfile={font}:text='{}':fontsize=20:fontcolor=0xf3ead0:x=16:y=h-32",
        testing::browser_battle::VideoRecorder::escape_filter_text(name)
    );
    for (index, (at, text)) in actions.iter().enumerate() {
        let begin = at.max(0.0);
        let end = actions
            .get(index.saturating_add(1))
            .map_or_else(|| f64::INFINITY, |(next_at, _)| next_at.max(0.0));
        let enable = if end.is_finite() {
            format!("gte(t,{begin:.2})*lt(t,{end:.2})")
        } else {
            format!("gte(t,{begin:.2})")
        };
        let _ = write!(
            chain,
            ",drawtext=fontfile={font}:text='{}':fontsize=20:fontcolor=0xf3ead0:x=520:y=h-32:enable='{enable}'",
            testing::browser_battle::VideoRecorder::escape_filter_text(text)
        );
    }
    chain.push_str("[v]");
    parts.push(chain);
    parts.join(";\n")
}

// no test_usage necessary
