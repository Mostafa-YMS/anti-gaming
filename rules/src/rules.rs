mod combine;

use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
    time::Duration,
};

use jiff::{
    Timestamp,
    civil::{Date, Weekday},
    tz::TimeZone,
};
use serde::{Deserialize, Serialize};

use crate::{
    calendar::{date_in_week, day_of, days_after, start_of, week_of},
    day::{AppId, Day, Owed},
    limit::DailyLimit,
    saved,
    wait::Wait,
};

const FIRST_DEFAULT_FREE_DAY: Weekday = Weekday::Friday;
const HOUR: Duration = Duration::from_secs(60 * 60);
const REMINDER: Duration = Duration::from_secs(30 * 60);
const SAVE_WARNING: Duration = Duration::from_secs(5 * 60);

/// What was in front during a stretch of time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Playing {
    Nothing,
    /// At least one clear game, even if unsure apps were in use too.
    Game,
    /// Only apps the detection is unsure about.
    Unsure(BTreeSet<AppId>),
}

/// Something to tell the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    /// 30 minutes or less are left.
    HalfHourLeft,
    /// 5 minutes or less are left, so it is time to save the game.
    SaveNow,
    /// Clear games close now, and stay blocked until the next day.
    TimeUp,
    /// This many whole hours were played on the free day.
    FreeDayHours(u64),
}

/// Why a day cannot become this week's free day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FreeDayError {
    /// More than the limit was already played on this week's free day.
    Locked,
    /// Today's time is already used up.
    TodayIsUsedUp,
    /// That day of the week has passed.
    Passed,
}

impl fmt::Display for FreeDayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Locked => "this week's free day is already used",
            Self::TodayIsUsedUp => "today's time is already used up",
            Self::Passed => "that day has passed",
        })
    }
}

impl std::error::Error for FreeDayError {}

/// Everything the rules remember.
///
/// Serde turns this into JSON and back, for the storage package. A field that
/// is renamed or removed changes the saved file, so the storage package then
/// needs a new format number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeRules {
    #[serde(with = "jiff::fmt::serde::tz::required")]
    zone: TimeZone,
    limit: DailyLimit,
    /// Each default free day, by the Saturday it starts on. It stays until the
    /// next one starts.
    #[serde(with = "saved::weekdays")]
    default_free_days: BTreeMap<Date, Weekday>,
    /// Free days picked for one week only, by the Saturday the week starts on.
    #[serde(with = "saved::weekdays")]
    picked_free_days: BTreeMap<Date, Weekday>,
    /// Days with the computer on, oldest first. The last one is `today`.
    past: Vec<Day>,
    today: Day,
    /// What was owed when the oldest day here began.
    owed_at_start: Owed,
    /// The newest day an online check has confirmed.
    confirmed: Option<Date>,
    /// The latest moment seen, so a clock moved back cannot shorten a wait.
    latest: Timestamp,
    limit_raise: Option<Wait<DailyLimit>>,
    #[serde(with = "saved::zone_change")]
    zone_change: Option<Wait<TimeZone>>,
    /// The day clear games are blocked on because the saved data could not be
    /// trusted.
    blocked: Option<Date>,
    /// Whether a clear game is open, even in the background. Not saved, because
    /// it is not true any more after a restart.
    #[serde(skip)]
    game_open: bool,
}

impl TimeRules {
    /// Starts the rules at setup, with Friday as the default free day.
    pub fn new(now: Timestamp, zone: TimeZone, limit: DailyLimit) -> Self {
        let today = day_of(now, &zone);
        Self {
            today: Day::new(today, limit),
            zone,
            limit,
            default_free_days: [(week_of(today), FIRST_DEFAULT_FREE_DAY)].into(),
            picked_free_days: BTreeMap::new(),
            past: Vec::new(),
            owed_at_start: Owed::default(),
            confirmed: None,
            latest: now,
            limit_raise: None,
            zone_change: None,
            blocked: None,
            game_open: false,
        }
    }

    /// The current day. It changes at 7:00 AM, not at midnight.
    pub fn today(&self) -> Date {
        self.today.date
    }

    pub fn limit(&self) -> DailyLimit {
        self.limit
    }

    /// Play counted today, in clear games and unsure apps together.
    pub fn played_today(&self) -> Duration {
        self.today.played()
    }

    /// The newest day an online check has confirmed.
    pub fn confirmed_day(&self) -> Option<Date> {
        self.confirmed
    }

    /// Play counted on each day that is still remembered, on both systems
    /// together. The oldest day comes first and today comes last.
    pub fn played_by_day(&self) -> impl Iterator<Item = (Date, Duration)> {
        self.days().map(|day| (day.date, day.played()))
    }

    /// Play left today for a game that is already open. `None` means today is
    /// the free day, with no limit.
    pub fn time_left(&self) -> Option<Duration> {
        if self.is_blocked_today() {
            return Some(self.today.left_to_save());
        }
        let owed = self.owed_unless_free(self.today())?;
        Some(self.today.left_in_open_game(owed))
    }

    /// Whether clear games have to be closed. Unsure apps never are.
    pub fn games_are_blocked(&self) -> bool {
        self.time_left() == Some(Duration::ZERO)
    }

    /// Whether another game may open. During the save warning of a sudden end,
    /// the open game goes on but no other one can start.
    pub fn can_start_game(&self) -> bool {
        !self.is_blocked_today() && self.has_unused_time()
    }

    /// Whether clear games are blocked until the next day because the saved
    /// data could not be trusted. This holds on the free day too.
    pub fn is_blocked_today(&self) -> bool {
        self.blocked == Some(self.today())
    }

    /// Blocks clear games until the next day, because the saved data could not
    /// be trusted. A game that is already open gets a save warning first.
    pub fn block_today(&mut self, game_is_open: bool) -> Option<Notice> {
        self.game_open |= game_is_open;
        self.with_save_warning(|rules| rules.blocked = Some(rules.today()))
    }

    /// The date of this week's free day.
    pub fn free_day(&self) -> Date {
        self.free_day_in(week_of(self.today()))
    }

    /// The date of next week's free day.
    pub fn next_free_day(&self) -> Date {
        self.free_day_in(self.next_week())
    }

    /// The default free day from next week on.
    pub fn default_free_day(&self) -> Weekday {
        self.default_free_day_in(self.next_week())
    }

    /// Counts one short stretch of time that just ended.
    ///
    /// - `now` is the best date and time the caller has. After an online check
    ///   that is the checked time plus uptime, because the computer's own clock
    ///   may still be wrong.
    /// - `elapsed` comes from the computer's uptime, without sleep, so changing
    ///   the date cannot change how much was played.
    /// - `game_open` says if a clear game is open now, even in the background.
    pub fn advance(
        &mut self,
        now: Timestamp,
        elapsed: Duration,
        playing: &Playing,
        game_open: bool,
    ) -> Vec<Notice> {
        self.latest = self.latest.max(now);
        self.game_open = game_open;

        let day = day_of(now, &self.zone);
        let mut notices = Vec::new();
        // The day never goes back here, even if the clock does. Only an online
        // check can do that.
        if day > self.today() {
            let since_seven = now.duration_since(start_of(day, &self.zone));
            let in_new_day = elapsed.min(since_seven.unsigned_abs());
            notices.extend(self.count(elapsed - in_new_day, playing));
            notices.extend(self.with_save_warning(|rules| rules.start_day(day)));
            notices.extend(self.count(in_new_day, playing));
        } else {
            notices.extend(self.count(elapsed, playing));
        }
        if !game_open {
            self.today.stop_saving();
        }
        notices
    }

    /// Asks for another daily limit.
    ///
    /// A lower one starts at once, and ends any wait to raise it. If less than
    /// five minutes would be left, the day keeps up to five to save the game.
    /// A higher one waits 24 hours.
    pub fn set_limit(&mut self, limit: DailyLimit, now: Timestamp) -> Option<Notice> {
        if limit > self.limit {
            Wait::ask(&mut self.limit_raise, limit, now.max(self.latest));
            return None;
        }
        self.limit_raise = None;
        if limit == self.limit {
            return None;
        }
        self.noticing(|rules| {
            let owed = rules.owed_on(rules.today());
            rules.limit = limit;
            rules.today.lower_limit(limit, SAVE_WARNING, owed);
        })
    }

    /// The higher limit that is waiting to start.
    pub fn limit_raise(&self) -> Option<&Wait<DailyLimit>> {
        self.limit_raise.as_ref()
    }

    pub fn cancel_limit_raise(&mut self) {
        self.limit_raise = None;
    }

    /// Asks for another time zone, which waits 24 hours.
    pub fn set_zone(&mut self, zone: TimeZone, now: Timestamp) {
        if zone == self.zone {
            self.zone_change = None;
        } else {
            Wait::ask(&mut self.zone_change, zone, now.max(self.latest));
        }
    }

    /// The time zone that is waiting to start.
    pub fn zone_change(&self) -> Option<&Wait<TimeZone>> {
        self.zone_change.as_ref()
    }

    pub fn cancel_zone_change(&mut self) {
        self.zone_change = None;
    }

    /// Changes the free day of every week from next Saturday on. A week with
    /// its own pick keeps it.
    pub fn set_default_free_day(&mut self, weekday: Weekday) {
        self.default_free_days.insert(self.next_week(), weekday);
    }

    /// Picks the free day of next week only.
    pub fn pick_next_free_day(&mut self, weekday: Weekday) {
        self.picked_free_days.insert(self.next_week(), weekday);
    }

    /// Picks the free day of this week only.
    pub fn pick_free_day(&mut self, weekday: Weekday) -> Result<Option<Notice>, FreeDayError> {
        let today = self.today();
        let week = week_of(today);
        let new = date_in_week(week, weekday);
        let old = self.free_day();

        if old == new {
            return Ok(None);
        }
        if self.played_over_limit(old) {
            return Err(FreeDayError::Locked);
        }
        if new < today {
            return Err(FreeDayError::Passed);
        }
        // A day with nothing played is not used up, even with a limit of 0.
        if new == today && !self.has_unused_time() && !self.played_today().is_zero() {
            return Err(FreeDayError::TodayIsUsedUp);
        }
        Ok(self.with_save_warning(|rules| {
            rules.picked_free_days.insert(week, weekday);
        }))
    }

    /// An online check says this app is not a game. Its time today is given
    /// back, and whatever is still owed for it is cancelled.
    pub fn clear_app(&mut self, app: &AppId) {
        for day in self.past.iter_mut().chain([&mut self.today]) {
            day.clear_app(app);
        }
    }

    /// An online check says an unsure app is a game. From now on it is counted
    /// as `Playing::Game`. If it is open and the hour is already over, it gets
    /// a save warning before it closes.
    pub fn app_is_a_game(&mut self, is_open: bool) -> Option<Notice> {
        self.game_open |= is_open;
        if !is_open || !self.games_are_blocked() {
            return None;
        }
        self.today.allow_saving(SAVE_WARNING);
        Some(Notice::SaveNow)
    }

    /// Corrects the day with the real time from an online check, and starts
    /// the changes that have waited 24 hours.
    pub fn check_date(&mut self, real: Timestamp) -> Option<Notice> {
        let notice = self.with_save_warning(|rules| {
            let real_day = day_of(real, &rules.zone);
            if real_day > rules.today() {
                rules.start_day(real_day);
            } else {
                // A confirmed day stays, for example after a time zone change.
                rules.go_back_to(rules.confirmed.map_or(real_day, |day| day.max(real_day)));
            }
            if let Some(limit) = Wait::finish(&mut rules.limit_raise, real) {
                rules.limit = limit;
                rules.today.limit = limit;
            }
            if let Some(zone) = Wait::finish(&mut rules.zone_change, real) {
                rules.zone = zone;
                let day = day_of(real, &rules.zone);
                if day > rules.today() {
                    rules.start_day(day);
                }
            }
        });
        self.latest = real;
        self.confirmed = Some(self.today());
        self.forget_old_days();
        notice
    }

    /// The clock was ahead. Play from the later dates belongs to `date`.
    fn go_back_to(&mut self, date: Date) {
        if date >= self.today() {
            return;
        }
        // Moving the clock forward does not end a block.
        self.blocked = self.blocked.map(|day| day.min(date));
        let keep = self.past.partition_point(|day| day.date < date);
        let mut later = self.past.split_off(keep);
        later.push(std::mem::replace(
            &mut self.today,
            Day::new(date, self.limit),
        ));
        let owed = self.owed_on(date);
        let owed_if_normal = self.owed_unless_free(date);

        for mut day in later {
            if day.date == date {
                // The limit may have changed on one of the later dates.
                if self.limit < day.limit {
                    day.lower_limit(self.limit, Duration::ZERO, owed);
                }
                day.limit = self.limit;
                self.today = day;
            } else {
                self.today.absorb(day, owed_if_normal);
            }
        }
    }

    fn start_day(&mut self, date: Date) {
        let mut finished = std::mem::replace(&mut self.today, Day::new(date, self.limit));
        finished.stop_saving();
        self.past.push(finished);
    }

    fn count(&mut self, time: Duration, playing: &Playing) -> Option<Notice> {
        self.noticing(|rules| match playing {
            Playing::Nothing => {}
            Playing::Game => {
                // A game takes a few seconds to close. They are not counted.
                let left = rules.time_left().unwrap_or(Duration::MAX);
                let owed = rules.owed_unless_free(rules.today());
                rules.today.add_games(time.min(left), owed);
            }
            Playing::Unsure(apps) => rules.today.add_unsure(apps.clone(), time),
        })
    }

    /// Runs a change that can end the time suddenly. A game that is open keeps
    /// up to five minutes, but never more than it had. They are owed later.
    fn with_save_warning(&mut self, change: impl FnOnce(&mut Self)) -> Option<Notice> {
        if !self.game_open {
            change(self);
            return None;
        }
        self.noticing(|rules| {
            let had = rules.time_left().unwrap_or(Duration::MAX);
            change(rules);
            let to_save = had.min(SAVE_WARNING);
            if rules.time_left().is_some_and(|left| left < to_save) {
                rules.today.allow_saving(to_save);
            }
        })
    }

    /// Runs a change, and tells what the user should hear about it.
    fn noticing(&mut self, change: impl FnOnce(&mut Self)) -> Option<Notice> {
        let hours = |rules: &Self| rules.played_today().as_secs() / HOUR.as_secs();
        let left_before = self.time_left().unwrap_or(Duration::MAX);
        let hours_before = hours(self);
        change(self);

        let Some(left) = self.time_left() else {
            return (hours(self) > hours_before).then(|| Notice::FreeDayHours(hours(self)));
        };
        // The most urgent one wins if the time passed several at once.
        [
            (Duration::ZERO, Notice::TimeUp),
            (SAVE_WARNING, Notice::SaveNow),
            (REMINDER, Notice::HalfHourLeft),
        ]
        .into_iter()
        .find(|(mark, _)| left_before > *mark && left <= *mark)
        .map(|(_, notice)| notice)
    }

    /// Whether today still has play that was not used, block or no block.
    fn has_unused_time(&self) -> bool {
        self.owed_unless_free(self.today())
            .is_none_or(|owed| !self.today.left(owed).is_zero())
    }

    fn next_week(&self) -> Date {
        days_after(week_of(self.today()), 7)
    }

    fn free_day_in(&self, week: Date) -> Date {
        let picked = self.picked_free_days.get(&week).copied();
        date_in_week(
            week,
            picked.unwrap_or_else(|| self.default_free_day_in(week)),
        )
    }

    fn default_free_day_in(&self, week: Date) -> Weekday {
        self.default_free_days
            .range(..=week)
            .next_back()
            .map_or(FIRST_DEFAULT_FREE_DAY, |(_, weekday)| *weekday)
    }

    fn is_free(&self, date: Date) -> bool {
        self.free_day_in(week_of(date)) == date
    }

    fn owed_unless_free(&self, date: Date) -> Option<Owed> {
        (!self.is_free(date)).then(|| self.owed_on(date))
    }

    fn played_over_limit(&self, date: Date) -> bool {
        self.days()
            .any(|day| day.date == date && day.played() > day.limit.duration())
    }

    fn days(&self) -> impl Iterator<Item = &Day> {
        self.past.iter().chain([&self.today])
    }

    /// What is owed when `date` begins, worked out from the days before it.
    ///
    /// Nothing owed is stored as a running total. Correcting an older day, or
    /// clearing an app, then corrects every day after it too.
    fn owed_on(&self, date: Date) -> Owed {
        let mut owed = self.owed_at_start;
        let mut next: Option<(Date, DailyLimit)> = None;

        for day in self.days().take_while(|day| day.date < date) {
            if let Some((from, limit)) = next {
                owed = self.owed_after_days_off(owed, from, day.date, limit);
            }
            if !self.is_free(day.date) {
                owed = day.owed_after(owed);
            }
            next = Some((days_after(day.date, 1), day.limit));
        }
        match next {
            Some((from, limit)) => self.owed_after_days_off(owed, from, date, limit),
            None => owed,
        }
    }

    /// Days with the computer off lose their hour like any unused day, so they
    /// pay back what is owed too.
    fn owed_after_days_off(
        &self,
        mut owed: Owed,
        mut date: Date,
        until: Date,
        limit: DailyLimit,
    ) -> Owed {
        while date < until && !owed.is_zero() {
            if !self.is_free(date) {
                let (_, still_owed) = owed.pay_from(limit.duration());
                if still_owed == owed {
                    break; // A limit of 0 never pays anything back.
                }
                owed = still_owed;
            }
            date = days_after(date, 1);
        }
        owed
    }

    /// Drops confirmed days that no rule can look at again.
    fn forget_old_days(&mut self) {
        // Last week stays, because what an unsure app owes from Friday can
        // still be cancelled in the new week.
        let oldest = days_after(week_of(self.today()), -7);
        let drop = self.past.partition_point(|day| day.date < oldest);
        if drop > 0 {
            let first_kept = self.past.get(drop).unwrap_or(&self.today).date;
            self.owed_at_start = self.owed_on(first_kept);
            self.past.drain(..drop);
        }
        self.picked_free_days.retain(|week, _| *week >= oldest);
        // The default from before that week may still be the current one.
        if let Some((&current, _)) = self.default_free_days.range(..=oldest).next_back() {
            self.default_free_days.retain(|week, _| *week >= current);
        }
    }
}
