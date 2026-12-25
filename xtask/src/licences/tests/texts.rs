use super::super::texts::Texts;

#[test]
fn a_text_that_differs_only_in_its_spaces_is_kept_once() {
    let mut texts = Texts::default();
    assert_eq!(texts.number("MIT\n  you may\r\n"), 1);
    assert_eq!(texts.number("ISC"), 2);
    assert_eq!(texts.number("MIT you\nmay"), 1);
    let file = texts.write();
    assert_eq!(file.matches("you may").count(), 1);
    assert!(file.contains("[1]\n\nMIT\n  you may\n"), "{file}");
    assert!(file.contains("[2]\n\nISC\n"), "{file}");
    assert!(!file.contains('\r'));
}

#[test]
fn a_named_text_stands_under_its_name_once() {
    let mut texts = Texts::default();
    texts.named("Zlib", "free");
    texts.named("Zlib", "free");
    let file = texts.write();
    assert_eq!(file.matches("Zlib").count(), 1);
    assert_eq!(file.matches("free").count(), 1);
}
