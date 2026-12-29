//! Fatia Finanças: o mês, os lançamentos e o planejamento.

mod flow;
mod ledger;
mod month;
mod own;
mod parts;
mod plan;
mod state;
mod view;

pub use state::{
    AccountEdit, Draft, FinanceMessage, FinanceState, FinanceTab, GoalEdit, MoneyGlance,
    OwnMessage, PlanEdit, Removed, Repeat, SliceChange, Slices, ThemeEdit, Way, When,
};
pub(crate) use view::view_finance;
