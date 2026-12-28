//! One test for each time rule, with real dates in Cairo.

mod common;

use anti_gaming_rules::{FreeDayError, Notice, Playing};
use common::*;
use jiff::civil::Weekday;

// The daily hour

#[test]
fn an_hour_of_play_gives_each_notice_once_and_then_blocks() {
    let mut rules = rules_on(1);

    let notices = game(&mut rules, 1, 70);

    assert_eq!(
        notices,
        [Notice::HalfHourLeft, Notice::SaveNow, Notice::TimeUp]
    );
    assert!(rules.games_are_blocked());
    assert_eq!(rules.played_today(), mins(60));
}

#[test]
fn unused_time_is_lost() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 10);

    assert_eq!(left_on(&mut rules, 2), Some(60));
}

#[test]
fn the_new_hour_starts_at_seven_in_the_middle_of_a_game() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 30);

    rules.advance(at(2, 6, 50), mins(10), &Playing::Game);
    assert_eq!(left(&rules), Some(20));

    // From 6:50 to 7:15. Ten minutes belong to the old day.
    rules.advance(at(2, 7, 15), mins(25), &Playing::Game);
    assert_eq!(left(&rules), Some(45));
}

#[test]
fn moving_the_clock_does_not_change_how_much_was_played() {
    let mut rules = rules_on(1);

    rules.advance(at(1, 23, 0), mins(5), &Playing::Game);
    rules.advance(at(1, 8, 0), mins(5), &Playing::Game);

    assert_eq!(left(&rules), Some(50));
}

// The daily limit

#[test]
fn a_lower_limit_starts_at_once() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 10);

    assert_eq!(
        rules.lower_limit(limit(30)),
        (true, Some(Notice::HalfHourLeft))
    );
    assert_eq!(left(&rules), Some(20));
    assert_eq!(left_on(&mut rules, 2), Some(30));
}

#[test]
fn a_limit_below_what_was_played_leaves_five_minutes_to_save() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 40);

    assert_eq!(rules.lower_limit(limit(30)), (true, Some(Notice::SaveNow)));
    assert_eq!(left(&rules), Some(5));

    // Those minutes are not owed later.
    assert_eq!(game(&mut rules, 1, 5), [Notice::TimeUp]);
    assert_eq!(left_on(&mut rules, 2), Some(30));
}

#[test]
fn lowering_the_limit_never_adds_time() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 58);

    rules.lower_limit(limit(30));
    rules.lower_limit(limit(0));

    assert_eq!(left(&rules), Some(2));
}

#[test]
fn lowering_cannot_raise() {
    let mut rules = rules_on(1);
    rules.lower_limit(limit(30));

    assert_eq!(rules.lower_limit(limit(60)), (false, None));
    assert_eq!(rules.limit(), limit(30));
}

// The free day

#[test]
fn there_is_no_free_day_until_one_is_picked_and_then_it_repeats() {
    let mut rules = rules_on(5);
    assert_eq!(rules.free_day(), None);

    rules.pick_free_day(Weekday::Monday).unwrap();

    assert_eq!(left_on(&mut rules, 6), Some(60));
    assert_eq!(left_on(&mut rules, 7), None);
    assert_eq!(left_on(&mut rules, 14), None);
    assert_eq!(left_on(&mut rules, 15), Some(60));
}

#[test]
fn the_free_day_has_a_notice_every_hour() {
    let mut rules = rules_on(5);
    rules.pick_free_day(Weekday::Saturday).unwrap();

    let notices = game(&mut rules, 5, 125);

    assert_eq!(notices, [Notice::FreeDayHours(1), Notice::FreeDayHours(2)]);
    assert!(!rules.games_are_blocked());
}

#[test]
fn the_free_day_moves_until_more_than_the_limit_is_played() {
    let mut rules = rules_on(5);
    rules.pick_free_day(Weekday::Saturday).unwrap();

    game(&mut rules, 5, 60);
    let mut moved = rules.clone();
    assert_eq!(moved.pick_free_day(Weekday::Monday), Ok(()));
    assert!(moved.games_are_blocked());

    game(&mut rules, 5, 1);
    assert_eq!(
        rules.pick_free_day(Weekday::Monday),
        Err(FreeDayError::Locked)
    );
}

#[test]
fn a_lower_limit_locks_the_free_day_sooner() {
    let mut rules = rules_on(5);
    rules.lower_limit(limit(30));
    rules.pick_free_day(Weekday::Saturday).unwrap();

    game(&mut rules, 5, 31);

    assert_eq!(
        rules.pick_free_day(Weekday::Monday),
        Err(FreeDayError::Locked)
    );
}

#[test]
fn a_free_day_that_was_not_used_can_still_move_later() {
    let mut rules = rules_on(5);
    rules.pick_free_day(Weekday::Saturday).unwrap();
    game(&mut rules, 5, 20);

    assert_eq!(left_on(&mut rules, 8), Some(60));
    assert_eq!(rules.pick_free_day(Weekday::Tuesday), Ok(()));
    assert_eq!(left(&rules), None);
}

#[test]
fn a_used_up_day_cannot_become_the_free_day() {
    let mut rules = rules_on(5);
    game(&mut rules, 5, 60);

    assert_eq!(
        rules.pick_free_day(Weekday::Saturday),
        Err(FreeDayError::TodayIsUsedUp)
    );
}

#[test]
fn a_limit_of_zero_still_has_a_free_day() {
    let mut rules = rules_on(5);
    rules.lower_limit(limit(0));

    assert_eq!(rules.pick_free_day(Weekday::Saturday), Ok(()));
    assert_eq!(left(&rules), None);
}

// Unsure apps

#[test]
fn an_unsure_app_uses_the_hour_and_extra_time_comes_off_the_next_one() {
    let mut rules = rules_on(1);

    play(&mut rules, 1, 85, &unsure("editor"));

    assert_eq!(rules.played_today(), mins(85));
    assert_eq!(left_on(&mut rules, 2), Some(35));
    assert_eq!(left_on(&mut rules, 3), Some(60));
}

#[test]
fn an_unsure_app_costs_at_most_one_day() {
    let mut rules = rules_on(1);
    play(&mut rules, 1, 500, &unsure("editor"));

    assert_eq!(left_on(&mut rules, 2), Some(0));
    assert_eq!(left_on(&mut rules, 3), Some(60));
}

#[test]
fn time_owed_waits_until_after_the_free_day() {
    let mut rules = rules_on(5);
    rules.pick_free_day(Weekday::Sunday).unwrap();
    play(&mut rules, 5, 85, &unsure("editor"));

    assert_eq!(left_on(&mut rules, 6), None);
    assert_eq!(left_on(&mut rules, 7), Some(35));
}

#[test]
fn a_cleared_app_gives_back_the_time_it_used_today() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 10);
    play(&mut rules, 1, 30, &unsure("editor"));

    rules.clear_app(&app("editor"));

    assert_eq!(left(&rules), Some(50));
}

#[test]
fn a_cleared_app_cancels_only_what_is_still_owed_for_it() {
    let mut rules = rules_on(1);
    play(&mut rules, 1, 85, &unsure("editor"));
    assert_eq!(left_on(&mut rules, 2), Some(35));

    let mut next_day = rules.clone();
    rules.clear_app(&app("editor"));
    assert_eq!(left(&rules), Some(60));

    left_on(&mut next_day, 3);
    next_day.clear_app(&app("editor"));
    assert_eq!(left(&next_day), Some(60));
}

#[test]
fn time_with_two_unsure_apps_comes_back_when_both_are_cleared() {
    let mut rules = rules_on(1);
    let both = Playing::Unsure([app("editor"), app("viewer")].into());
    play(&mut rules, 1, 20, &both);
    assert_eq!(left(&rules), Some(40));

    rules.clear_app(&app("editor"));
    assert_eq!(left(&rules), Some(40));

    rules.clear_app(&app("viewer"));
    assert_eq!(left(&rules), Some(60));
}

#[test]
fn time_given_back_does_not_count_twice_after_lowering_the_limit() {
    let mut rules = rules_on(1);
    play(&mut rules, 1, 30, &unsure("editor"));
    game(&mut rules, 1, 10);
    rules.lower_limit(limit(20));

    rules.clear_app(&app("editor"));

    assert_eq!(left(&rules), Some(10));
}

// A wrong date

#[test]
fn play_from_a_date_moved_forward_comes_off_the_next_hour() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 60);
    game(&mut rules, 2, 25); // Really still the 1st.

    rules.check_date(at(1, 13, 0));

    assert!(rules.games_are_blocked());
    assert_eq!(left_on(&mut rules, 2), Some(35));
    assert_eq!(left_on(&mut rules, 3), Some(60));
}

#[test]
fn more_than_an_hour_owed_carries_over() {
    let mut rules = rules_on(1);
    for day in 1..=3 {
        game(&mut rules, day, 60);
    }

    rules.check_date(at(1, 13, 0));

    assert_eq!(left_on(&mut rules, 2), Some(0));
    assert_eq!(left_on(&mut rules, 3), Some(0));
    assert_eq!(left_on(&mut rules, 4), Some(60));
}

#[test]
fn moving_the_date_to_the_free_day_gives_nothing() {
    let mut rules = rules_on(5);
    rules.pick_free_day(Weekday::Monday).unwrap();
    game(&mut rules, 7, 90); // Really still Saturday the 5th.

    rules.check_date(at(5, 13, 0));

    assert_eq!(left_on(&mut rules, 6), Some(30));
    assert_eq!(left_on(&mut rules, 7), None);
}

#[test]
fn without_a_check_a_corrected_clock_does_not_go_back_a_day() {
    let mut rules = rules_on(1);
    game(&mut rules, 2, 60);

    assert_eq!(left_on(&mut rules, 1), Some(0));
    assert_eq!(rules.today(), jiff::civil::date(2026, 12, 2));
    assert_eq!(left_on(&mut rules, 3), Some(60));
}

#[test]
fn games_owed_from_a_wrong_date_are_not_hidden_behind_an_unsure_app() {
    let mut rules = rules_on(1);
    play(&mut rules, 1, 300, &unsure("editor"));
    left_on(&mut rules, 2);
    game(&mut rules, 3, 60); // Really still the 1st.

    rules.check_date(at(1, 20, 0));

    // One day for the unsure app, then one day for the games.
    assert_eq!(left_on(&mut rules, 2), Some(0));
    assert_eq!(left_on(&mut rules, 3), Some(0));
    assert_eq!(left_on(&mut rules, 4), Some(60));
}

#[test]
fn a_check_moves_a_slow_clock_forward() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 60);

    rules.check_date(at(3, 9, 0));

    assert_eq!(left(&rules), Some(60));
}

#[test]
fn days_with_the_computer_off_pay_back_too() {
    let mut rules = rules_on(1);
    play(&mut rules, 1, 85, &unsure("editor"));

    assert_eq!(left_on(&mut rules, 3), Some(60));
}
