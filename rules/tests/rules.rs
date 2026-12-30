//! One test for each time rule, with real dates in Cairo.

mod common;

use anti_gaming_rules::{FreeDayError, Notice, Playing, TimeRules};
use common::*;
use jiff::{
    civil::{Weekday, date},
    tz::TimeZone,
};

fn lower(rules: &mut TimeRules, minutes: u32) -> Option<Notice> {
    rules.set_limit(limit(minutes), at(1, 12, 0))
}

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

    rules.advance(at(2, 6, 50), mins(10), &Playing::Game, true);
    assert_eq!(left(&rules), Some(20));

    // From 6:50 to 7:15. Ten minutes belong to the old day.
    rules.advance(at(2, 7, 15), mins(25), &Playing::Game, true);
    assert_eq!(left(&rules), Some(45));
}

#[test]
fn moving_the_clock_does_not_change_how_much_was_played() {
    let mut rules = rules_on(1);

    rules.advance(at(1, 23, 0), mins(5), &Playing::Game, true);
    rules.advance(at(1, 8, 0), mins(5), &Playing::Game, true);

    assert_eq!(left(&rules), Some(50));
}

// The daily limit

#[test]
fn a_lower_limit_starts_at_once() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 10);

    assert_eq!(lower(&mut rules, 30), Some(Notice::HalfHourLeft));
    assert_eq!(left(&rules), Some(20));
    assert_eq!(left_on(&mut rules, 2), Some(30));
}

#[test]
fn a_limit_below_what_was_played_leaves_five_minutes_to_save() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 40);

    assert_eq!(lower(&mut rules, 30), Some(Notice::SaveNow));
    assert_eq!(left(&rules), Some(5));

    // Those minutes are not owed later.
    assert_eq!(game(&mut rules, 1, 5), [Notice::TimeUp]);
    assert_eq!(left_on(&mut rules, 2), Some(30));
}

#[test]
fn lowering_the_limit_never_adds_time() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 58);

    lower(&mut rules, 30);
    lower(&mut rules, 0);

    assert_eq!(left(&rules), Some(2));
}

// The free day

#[test]
fn friday_is_the_free_day_from_the_first_week() {
    let mut rules = rules_on(1);

    assert_eq!(rules.free_day(), date(2026, 12, 4));
    assert_eq!(left_on(&mut rules, 3), Some(60));
    assert_eq!(left_on(&mut rules, 4), None);
    assert_eq!(left_on(&mut rules, 5), Some(60));
    assert_eq!(left_on(&mut rules, 11), None);
}

#[test]
fn a_new_default_starts_next_saturday_and_stays() {
    let mut rules = rules_on(1);

    rules.set_default_free_day(Weekday::Monday);

    assert_eq!(rules.default_free_day(), Weekday::Monday);
    assert_eq!(rules.free_day(), date(2026, 12, 4));
    assert_eq!(left_on(&mut rules, 7), None);
    assert_eq!(left_on(&mut rules, 11), Some(60));
    assert_eq!(left_on(&mut rules, 14), None);
}

#[test]
fn picking_this_weeks_free_day_changes_only_this_week() {
    let mut rules = rules_on(1);

    rules.pick_free_day(Weekday::Wednesday).unwrap();

    assert_eq!(left_on(&mut rules, 2), None);
    assert_eq!(left_on(&mut rules, 4), Some(60));
    assert_eq!(left_on(&mut rules, 9), Some(60));
    assert_eq!(left_on(&mut rules, 11), None);
}

#[test]
fn picking_next_weeks_free_day_changes_only_next_week() {
    let mut rules = rules_on(1);

    rules.pick_next_free_day(Weekday::Monday);
    // The pick wins over a new default.
    rules.set_default_free_day(Weekday::Sunday);

    assert_eq!(rules.next_free_day(), date(2026, 12, 7));
    assert_eq!(left_on(&mut rules, 4), None);
    assert_eq!(left_on(&mut rules, 6), Some(60));
    assert_eq!(left_on(&mut rules, 7), None);
    assert_eq!(left_on(&mut rules, 13), None);
}

#[test]
fn next_weeks_free_day_can_be_picked_after_this_one_is_used() {
    let mut rules = rules_on(4);
    game(&mut rules, 4, 90);

    assert_eq!(
        rules.pick_free_day(Weekday::Friday),
        Ok(None),
        "it already is the free day"
    );
    rules.pick_next_free_day(Weekday::Saturday);

    assert_eq!(left_on(&mut rules, 5), None);
    assert_eq!(left_on(&mut rules, 11), Some(60));
}

#[test]
fn a_day_that_has_passed_cannot_become_the_free_day() {
    let mut rules = rules_on(1);

    assert_eq!(
        rules.pick_free_day(Weekday::Monday),
        Err(FreeDayError::Passed)
    );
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
    assert_eq!(
        moved.pick_free_day(Weekday::Monday),
        Ok(Some(Notice::SaveNow))
    );
    assert!(!moved.can_start_game());

    game(&mut rules, 5, 1);
    assert_eq!(
        rules.pick_free_day(Weekday::Monday),
        Err(FreeDayError::Locked)
    );
}

#[test]
fn a_lower_limit_locks_the_free_day_sooner() {
    let mut rules = rules_on(5);
    lower(&mut rules, 30);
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
    assert_eq!(rules.pick_free_day(Weekday::Tuesday), Ok(None));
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
    lower(&mut rules, 0);

    assert_eq!(rules.pick_free_day(Weekday::Saturday), Ok(None));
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
    lower(&mut rules, 20);

    rules.clear_app(&app("editor"));

    assert_eq!(left(&rules), Some(10));
}

// A wrong date

#[test]
fn play_from_a_date_moved_forward_comes_off_the_next_hour() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 60);
    game(&mut rules, 2, 25); // Really still the 1st.
    left_on(&mut rules, 2); // The game is closed now.

    rules.check_date(at(1, 13, 0));

    assert!(rules.games_are_blocked());
    assert_eq!(left_on(&mut rules, 2), Some(35));
    assert_eq!(left_on(&mut rules, 3), Some(60));
}

#[test]
fn more_than_an_hour_owed_carries_over() {
    let mut rules = rules_on(5);
    for day in 5..=7 {
        game(&mut rules, day, 60);
    }

    rules.check_date(at(5, 13, 0));

    assert_eq!(left_on(&mut rules, 6), Some(0));
    assert_eq!(left_on(&mut rules, 7), Some(0));
    assert_eq!(left_on(&mut rules, 8), Some(60));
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
    assert_eq!(rules.today(), date(2026, 12, 2));
    assert_eq!(left_on(&mut rules, 3), Some(60));
}

#[test]
fn games_owed_from_a_wrong_date_are_not_hidden_behind_an_unsure_app() {
    let mut rules = rules_on(5);
    play(&mut rules, 5, 300, &unsure("editor"));
    left_on(&mut rules, 6);
    game(&mut rules, 7, 60); // Really still the 5th.

    rules.check_date(at(5, 20, 0));

    // One day for the unsure app, then one day for the games.
    assert_eq!(left_on(&mut rules, 6), Some(0));
    assert_eq!(left_on(&mut rules, 7), Some(0));
    assert_eq!(left_on(&mut rules, 8), Some(60));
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

// A sudden end while a game is open

#[test]
fn moving_the_free_day_away_leaves_five_minutes_to_save() {
    let mut rules = rules_on(5);
    rules.pick_free_day(Weekday::Saturday).unwrap();
    game(&mut rules, 5, 60);

    let notice = rules.pick_free_day(Weekday::Monday);

    assert_eq!(notice, Ok(Some(Notice::SaveNow)));
    assert_eq!(left(&rules), Some(5));
    assert!(!rules.can_start_game());

    // Those minutes come off the next hour.
    game(&mut rules, 5, 20);
    assert!(rules.games_are_blocked());
    assert_eq!(left_on(&mut rules, 6), Some(55));
}

#[test]
fn a_corrected_date_leaves_five_minutes_to_save() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 60);
    game(&mut rules, 2, 25); // Really still the 1st.

    assert_eq!(rules.check_date(at(1, 13, 0)), Some(Notice::SaveNow));
    game(&mut rules, 1, 20);

    assert_eq!(left_on(&mut rules, 2), Some(30));
}

#[test]
fn an_app_that_turns_out_to_be_a_game_gets_five_minutes_to_save() {
    let mut rules = rules_on(1);
    play(&mut rules, 1, 100, &unsure("mystery"));

    assert_eq!(rules.app_is_a_game(true), Some(Notice::SaveNow));
    game(&mut rules, 1, 20);

    // 40 minutes as an unsure app, and 5 to save.
    assert_eq!(left_on(&mut rules, 2), Some(15));
}

#[test]
fn a_new_day_with_no_time_leaves_five_minutes_to_save() {
    let mut rules = rules_on(5);
    rules.pick_free_day(Weekday::Saturday).unwrap();
    lower(&mut rules, 0);

    let notices = rules.advance(at(6, 7, 1), mins(2), &Playing::Game, true);

    assert_eq!(notices, [Notice::SaveNow]);
    assert_eq!(left(&rules), Some(4));
}

#[test]
fn the_save_warning_ends_when_the_game_closes() {
    let mut rules = rules_on(5);
    rules.pick_free_day(Weekday::Saturday).unwrap();
    game(&mut rules, 5, 60);
    rules.pick_free_day(Weekday::Monday).unwrap();

    rules.advance(at(5, 13, 0), mins(1), &Playing::Game, false);

    assert!(rules.games_are_blocked());
    assert_eq!(left_on(&mut rules, 6), Some(59));
}

#[test]
fn there_is_no_save_warning_without_an_open_game() {
    let mut rules = rules_on(1);
    game(&mut rules, 1, 60);
    game(&mut rules, 2, 25);
    left_on(&mut rules, 2); // The game is closed now.

    assert_eq!(rules.check_date(at(1, 13, 0)), None);
    assert!(rules.games_are_blocked());
}

// The 24-hour wait

#[test]
fn a_higher_limit_waits_a_full_day_and_an_online_check() {
    let mut rules = rules_on(1);
    lower(&mut rules, 30);
    assert_eq!(rules.set_limit(limit(45), at(1, 18, 0)), None);

    rules.check_date(at(2, 17, 59));
    assert_eq!(left(&rules), Some(30));

    // The time has passed, but nothing online has confirmed it.
    assert_eq!(left_on(&mut rules, 3), Some(30));

    rules.check_date(at(3, 13, 0));
    assert_eq!(left(&rules), Some(45));
    assert_eq!(rules.limit_raise(), None);
}

#[test]
fn moving_the_date_does_not_finish_a_wait() {
    let mut rules = rules_on(1);
    lower(&mut rules, 30);
    rules.set_limit(limit(60), at(1, 12, 0));

    left_on(&mut rules, 5);
    rules.check_date(at(1, 13, 0));

    assert_eq!(rules.limit(), limit(30));
}

#[test]
fn a_clock_moved_back_does_not_shorten_a_wait() {
    let mut rules = rules_on(3);
    lower(&mut rules, 30);

    rules.set_limit(limit(60), at(1, 12, 0));
    rules.check_date(at(3, 13, 0));

    assert_eq!(rules.limit(), limit(30));
}

#[test]
fn a_wait_asked_for_with_a_fast_clock_counts_from_the_check() {
    let mut rules = rules_on(1);
    lower(&mut rules, 30);
    rules.set_limit(limit(60), at(9, 12, 0));

    rules.check_date(at(1, 13, 0));
    rules.check_date(at(2, 12, 59));
    assert_eq!(rules.limit(), limit(30));

    rules.check_date(at(2, 13, 0));
    assert_eq!(rules.limit(), limit(60));
}

#[test]
fn a_new_request_starts_a_new_wait() {
    let mut rules = rules_on(1);
    lower(&mut rules, 30);
    rules.set_limit(limit(35), at(1, 12, 0));
    rules.set_limit(limit(60), at(2, 11, 0));

    rules.check_date(at(2, 13, 0));
    assert_eq!(rules.limit(), limit(30));

    rules.check_date(at(3, 11, 0));
    assert_eq!(rules.limit(), limit(60));
}

#[test]
fn cancelling_or_lowering_ends_the_wait() {
    let mut rules = rules_on(1);
    lower(&mut rules, 30);

    rules.set_limit(limit(60), at(1, 12, 0));
    rules.cancel_limit_raise();
    assert_eq!(rules.limit_raise(), None);

    rules.set_limit(limit(60), at(1, 12, 0));
    lower(&mut rules, 20);
    rules.check_date(at(3, 12, 0));
    assert_eq!(rules.limit(), limit(20));
}

#[test]
fn a_new_time_zone_waits_and_then_moves_seven_o_clock() {
    let mut rules = rules_on(1);
    let tokyo = TimeZone::get("Asia/Tokyo").unwrap();
    rules.set_zone(tokyo, at(1, 12, 0));

    // 7:00 AM in Tokyo is midnight in Cairo.
    rules.advance(at(2, 1, 0), mins(0), &Playing::Nothing, false);
    assert_eq!(rules.today(), date(2026, 12, 1));

    rules.check_date(at(2, 12, 0));
    rules.advance(at(3, 1, 0), mins(0), &Playing::Nothing, false);
    assert_eq!(rules.today(), date(2026, 12, 3));
}

#[test]
fn a_time_zone_further_west_does_not_take_the_day_back() {
    let mut rules = rules_on(1);
    let new_york = TimeZone::get("America/New_York").unwrap();
    rules.set_zone(new_york, at(1, 8, 0));
    game(&mut rules, 1, 60);
    left_on(&mut rules, 2);
    rules.check_date(at(2, 12, 30));
    game(&mut rules, 2, 20);

    // Still the 1st in New York, where it is before 7:00 AM.
    rules.check_date(at(2, 13, 0));

    assert_eq!(rules.today(), date(2026, 12, 2));
    assert_eq!(left(&rules), Some(40));
}
