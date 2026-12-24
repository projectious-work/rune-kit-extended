//! Measuring text for labels and ticks. No gap.

#[cfg(test)]
mod tests {
    use rune::TextStyle;
    use rune::text::measure;

    #[test]
    fn width_grows_with_the_text_and_wrapping_adds_height() {
        let style = TextStyle::new(12.0, 400.0);
        let text = "one two three four";

        let (short, line) = measure("one", &[], style, None);
        let (long, _) = measure(text, &[], style, None);
        let (wrapped, height) = measure(text, &[], style, Some(short * 2.0));

        assert!(short > 0.0 && long > short);
        assert!(wrapped <= short * 2.0);
        assert!(height > line);
    }
}
