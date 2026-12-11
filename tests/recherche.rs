use devstats::recherche::login;

#[test]
fn pseudos_valides() {
    for q in ["arthur-pbty", "Arthur-PBTY", "https://github.com/arthur-pbty", "github.com/arthur-pbty/regates", "@arthur-pbty", " www.github.com/arthur-pbty/ ", "http://github.com/Arthur-pbty?tab=repositories", "https://github.com/arthur-pbty#x"] {
        assert_eq!(login(q).as_deref(), Some("arthur-pbty"), "{q}");
    }
    assert_eq!(login("a").as_deref(), Some("a"));
    assert_eq!(login(&"x".repeat(39)).as_deref(), Some("x".repeat(39).as_str()));
}

#[test]
fn saisies_refusees() {
    for q in ["", "  ", "-abc", "abc-", "a--b", "a_b", "https://gitlab.com/arthur", "github.com/", "github.com/orgs/x", "github.com/settings", "deux mots"] {
        assert_eq!(login(q), None, "{q}");
    }
    assert_eq!(login(&"x".repeat(40)), None);
}
