mod billing;
mod demo;
mod tickets;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("billing:run").daily_at("02:00");
    schedule.command("tickets:close-inactive").hourly();
}
