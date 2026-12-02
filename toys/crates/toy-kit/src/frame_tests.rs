use super::{write_whole, Run};

#[test]
fn a_surface_that_gives_no_frames_is_logged_now_and_then() {
    let mut run = Run::default();
    let logged: Vec<u64> = (0..3 * Run::EVERY).filter_map(|_| run.miss()).collect();
    assert_eq!(logged, vec![1, Run::EVERY, 2 * Run::EVERY, 3 * Run::EVERY]);
    // a frame drawn ends the run: the next miss is logged at once
    run.end();
    assert_eq!(run.miss(), Some(1));
    assert_eq!(run.miss(), None);
}

#[test]
fn a_scale_that_isnt_one_starts_at_one() {
    for bad in [0.0, -2.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(crate::scale_or(bad, 1.0), 1.0, "{bad}");
    }
    assert_eq!(crate::scale_or(3.0, 1.0), 3.0);
    assert_eq!(crate::scale_or(1e-9, 1.0), 0.1);
    assert_eq!(crate::scale_or(1e9, 1.0), 32.0);
}

#[test]
fn a_save_is_written_whole_and_leaves_nothing_beside_it() {
    let dir = std::env::temp_dir().join(format!("toy-kit-save-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("state.json");
    write_whole(&path, "{\"a\": 1}").unwrap();
    write_whole(&path, "{\"b\": 2}").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "{\"b\": 2}");
    let names: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names, vec!["state.json"]);
    // a save that can't be written leaves the last one as it was
    let blocked = dir.join("blocked.json");
    std::fs::write(&blocked, "old").unwrap();
    std::fs::create_dir_all(dir.join("blocked.json.tmp")).unwrap();
    assert!(write_whole(&blocked, "new").is_err());
    assert_eq!(std::fs::read_to_string(&blocked).unwrap(), "old");
    std::fs::remove_dir_all(&dir).unwrap();
}
