use std::cmp;

use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use rusty_money::iso;
use rusty_money::iso::Currency;
use serde::{Deserialize, Serialize};
use crate::data::tooling::transaction_parts_serde;
use crate::data::tooling::id_transaction_parts_serde;
use crate::standard::sync::ComPrint;
use crate::standard::version_control::MergeResolution;
use materialui::materials::MaterialColors;
use uuid::Uuid;
use crate::standard::filter::Filter;
use crate::standard::parse::FlowTypes;
use crate::standard::transaction::{Date, Months, Tag, Transaction, Value};
use schrod::Schrod;
use schrod::Schrod::{Pass};

/// An enumeration of the available `Filter`s.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Filters {
    Primary,
    DeepDive1,
    DeepDive2,
}



/// Tracks individual actions that build `SaveData` over time.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BankAction {
    /// Adds a `Transaction`.
    AddTransaction { new_transaction: Transaction },
    
    /// Adds a `Transaction` from finished parts.
    #[serde(with = "transaction_parts_serde")]
    AddTransactionFromParts { value: Value, date: Date, description: String, tags: Vec<Tag> },
    
    /// Adds a `Transaction` from raw parts.
    AddTransactionFromRawParts { value_string: String, currency_string: String, date: Date, description: String, tags: Vec<Tag> },
    
    /// Edits a `Transaction`.
    EditTransaction { new_and_improved_transaction: Transaction },
    
    /// Edits a `Transaction` from finished parts.
    #[serde(with = "id_transaction_parts_serde")]
    EditTransactionFromParts { transaction_id: Uuid, value: Value, date: Date, description: String, tags: Vec<Tag> },
    
    /// Edits a `Transaction` from raw parts.
    EditTransactionFromRawParts { transaction_id: Uuid, value_string: String, currency_string: String, date: Date, description: String, tags: Vec<Tag> },
    
    /// Removes a `Transaction`.
    RemoveTransaction { transaction_id: Uuid },


    
    /// Gets the main `Currency` of the `CurrencyExchange`.
    SetMainCurrency { new_main_currency_string: String },
    
    /// Sets the time price from a `String`.
    SetTimePrice { new_time_price_string: String },
    
    /// Sets the flow type.
    SetFlowType { new_flow_type: FlowTypes },
    
    /// Sets an `ExchangeRate`.
    SetExchangeRate { from: String, to: String, rate: Decimal },
    
    /// Replaces the `CurrencyExchange` with a refreshed one.
    /// Refreshing takes a long time so it is best done on a sepparate thread.
    SetRefreshedCurrencyExchange { refreshed_currency_exchange: CurrencyExchange },


    
    /// Sets a `TagRegistration`.
    /// If the `Tag` does not exist in the `registry`, a new `TagRegistration` is created.
    /// If the `Tag` does exist in the `registry`, the existing `TagRegistration` is edited.
    SetTagRegistration { reference_tag: Tag, color: MaterialColors },
    
    /// Edits an existing `Tag` in the `registry`.
    ChangeTagRegistration { old_reference_tag: Tag, new_reference_tag: Tag },
    
    /// Removes a `Tag` from the `registry`.
    RemoveTagRegistration { reference_tag: Tag },
    
    /// Updates the `registry` to match the given `Tag`s, removing unnecessary `TagRegistration`s and
    /// adding unregistered `Tag`s.
    /// Updating takes a long time so it is best done on a sepparate thread.
    SetUpdatedTagRegistry { updated_tag_registry: TagRegistry },
}
impl ComPrint for BankAction {
    fn com_type(&self) -> String {
        match self {
            BankAction::AddTransaction { .. } => "[Add transaction]".to_string(),
            BankAction::AddTransactionFromParts { .. } => "[Add transaction from parts]".to_string(),
            BankAction::AddTransactionFromRawParts { .. } => "[Add transaction from raw parts]".to_string(),
            BankAction::EditTransaction { .. } => "[Edit transaction]".to_string(),
            BankAction::EditTransactionFromParts { .. } => "[Edit transaction from parts]".to_string(),
            BankAction::EditTransactionFromRawParts { .. } => "[Edit transaction from raw parts]".to_string(),
            BankAction::RemoveTransaction { .. } => "[Remove transaction]".to_string(),
            BankAction::SetMainCurrency { .. } => "[Set main currency]".to_string(),
            BankAction::SetTimePrice { .. } => "[Set time price]".to_string(),
            BankAction::SetFlowType { .. } => "[Set flow type]".to_string(),
            BankAction::SetExchangeRate { .. } => "[Set exchange rate]".to_string(),
            BankAction::SetRefreshedCurrencyExchange { .. } => "[Set refreshed currency exchange]".to_string(),
            BankAction::SetTagRegistration { .. } => "[Set tag registration]".to_string(),
            BankAction::ChangeTagRegistration { .. } => "[Change tag registration]".to_string(),
            BankAction::RemoveTagRegistration { .. } => "[Remove tag registration]".to_string(),
            BankAction::SetUpdatedTagRegistry { .. } => "[Set updated tag registration]".to_string(),
        }
    }

    fn com_details(&self) -> String { self.com_type() }
}



/// Holds a list of all the `Transaction`s.
pub struct Bank {
    /// The central list of all `Transaction`s.
    ledger: Vec<Transaction>,
    /// Whenever a change is made, a new ledger version is logged for comparison
    /// with the server (optional sync).
    history: Vec<Uuid>,
    /// Holds local copies of all necessary currency exchange rates.
    pub currency_exchange: CurrencyExchange,
    /// The `TagRegistry`.
    pub tag_registry: TagRegistry,
    /// The primary `Filter`.
    pub primary_filter: Filter,
    /// The first deep dive `Filter`.
    pub deep_dive_1_filter: Filter,
    /// The second deep dive `Filter`.
    pub deep_dive_2_filter: Filter,
}
impl Default for Bank {
    /// Creates a new default `Bank` object.
    fn default() -> Bank {
        Bank::new()
    }
}
impl Bank {
    // initializing
    /// Creates a new `Bank` object.
    #[must_use]
    fn new() -> Bank {
        Bank {
            ledger: Vec::new(),
            history: vec![Uuid::new_v4()],
            currency_exchange: CurrencyExchange::default(),
            tag_registry: TagRegistry::new(),
            primary_filter: Filter::default(),
            deep_dive_1_filter: Filter::default(),
            deep_dive_2_filter: Filter::default(),
        }
    }

    /// Initializes the `Bank`.
    pub fn init(&mut self, history: Vec<Uuid>, transactions: Vec<Transaction>, currency_exchange: CurrencyExchange, tag_registry: TagRegistry) {
        let history = if history.is_empty() { vec![Uuid::new_v4()] } else { history };
        self.history = history;
        self.load_transactions(transactions);
        self.init_filter_dates();
        self.currency_exchange = currency_exchange;
        self.tag_registry = tag_registry;
    }
    
    /// Loads `Transaction`s into the `Bank`.
    /// This is used when loading from `SaveData`.
    pub fn load_transactions(&mut self, transactions: Vec<Transaction>) {
        self.ledger = transactions;
        self.refilter();
    }



    // management
    /// Sorts the `ledger` by `Date`.
    fn sort_ledger(&mut self) {
        self.ledger.sort_by_key(|a| cmp::Reverse(a.date.as_value()));
    }

    /// Perfroms an action to the `Bank`.
    /// If a failure is returned, the `Bank` will be unchanged and a new version will be NOT added to the `history`.
    /// `perform()` also takes an optional `new_version` parameter that can be used when the resulting new revision
    /// already has an assigned version.
    #[must_use]
    #[allow(clippy::too_many_lines)] // this is inherently a large function by design
    pub fn perform(&mut self, action: BankAction, new_version: Option<Uuid>) -> Schrod<()> {
        let mut bump_version = true;
        let result = match action {
            // transactions
            BankAction::AddTransaction { new_transaction } => {
                self.ledger.push(new_transaction);
                self.refilter();
                Pass(())
            },

            BankAction::AddTransactionFromParts { value, date, description, tags } => {
                let new_transaction_result = Transaction::new_from_parts(value, date, description, tags);
                if new_transaction_result.is_fail() {
                    return new_transaction_result
                        .convert("Bank::perform() - AddTransactionFromParts")
                        .fail("Failed to add a new transaction from raw parts.", "Bank::perform() - AddTransactionFromParts")
                }
                
                let new_transaction = new_transaction_result.wont_fail("This is past an is_fail() guard clause.", "Bank::perform() - AddTransactionFromParts");
                self.ledger.push(new_transaction);
                self.refilter();
                Pass(())
            },

            BankAction::AddTransactionFromRawParts { value_string, currency_string, date, description, tags } => {
                let new_transaction_result = Transaction::new_from_raw(&value_string, &currency_string, date, description, tags);
                if new_transaction_result.is_fail() {
                    return new_transaction_result
                        .convert("Bank::perform() - AddTransactionFromRawParts")
                        .fail("Failed to add a new transaction from raw parts.", "Bank::perform() - AddTransactionFromRawParts")
                }
                
                let new_transaction = new_transaction_result.wont_fail("This is past an is_fail() guard clause.", "Bank::perform() - AddTransactionFromRawParts");
                self.ledger.push(new_transaction);
                self.refilter();
                Pass(())
            }
            
            BankAction::EditTransaction { new_and_improved_transaction } => {
                let source_transaction_result = self.get_mut(new_and_improved_transaction.get_id());
                if source_transaction_result.is_fail() {
                    return source_transaction_result
                        .convert("Bank::perform() - EditTransaction")
                        .fail("Failed to edit a transaction.", "Bank::perform() - EditTransaction")
                }
                
                let source_transaction = source_transaction_result.wont_fail("This is past an is_fail() guard clause.", "Bank::perform() - EditTransaction");
                source_transaction.edit(new_and_improved_transaction.value, new_and_improved_transaction.date, new_and_improved_transaction.description, new_and_improved_transaction.tags);
                self.refilter();
                Pass(())
            },

            BankAction::EditTransactionFromParts { transaction_id, value, date, description, tags } => {
                let source_transaction_result = self.get_mut(transaction_id);
                if source_transaction_result.is_fail() {
                    return source_transaction_result
                        .convert("Bank::perform() - EditTransactionFromParts")
                        .fail("Failed to edit a transaction.", "Bank::perform() - EditTransactionFromParts")
                }
                
                let source_transaction = source_transaction_result.wont_fail("This is past an is_fail() guard clause.", "Bank::perform() - EditTransactionFromParts");
                source_transaction.edit(value, date, description, tags);
                self.refilter();
                Pass(())
            }

            BankAction::EditTransactionFromRawParts { transaction_id, value_string, currency_string, date, description, tags } => {
                let source_transaction_result = self.get_mut(transaction_id);
                if source_transaction_result.is_fail() {
                    return source_transaction_result
                        .convert("Bank::perform() - EditTransactionFromRawParts")
                        .fail("Failed to edit a transaction.", "Bank::perform() - EditTransactionFromRawParts")
                }
                
                let source_transaction = source_transaction_result.wont_fail("This is past an is_fail() guard clause.", "Bank::perform() - EditTransactionFromRawParts");
                let edit_result = source_transaction.edit_with_raw_parts(&value_string, &currency_string, date, description, tags);
                if edit_result.is_fail() {
                    return edit_result
                        .convert("Bank::perform() - EditTransactionFromRawParts")
                        .fail("Failed to edit a transaction.", "Bank::perform() - EditTransactionFromRawParts")
                }
                
                self.refilter();
                Pass(())
            }

            BankAction::RemoveTransaction { transaction_id } => {
                for i in 0..self.ledger.len() {
                    let transaction = &mut self.ledger[i];
                    if transaction.get_id() == transaction_id {
                        self.ledger.remove(i);
                        self.refilter();
                        return Pass(());
                    }
                }
                
                Schrod::new_fail("Transaction could not be found!", "Bank::perform() - RemoveTransaction")
                    .fail("Failed to remove Transaction.", "Bank::perform() - RemoveTransaction")
            },



            // currency exchange
            BankAction::SetMainCurrency { new_main_currency_string } => {
                self.currency_exchange.set_main_currency(&new_main_currency_string)
            },

            BankAction::SetTimePrice { new_time_price_string } => {
                self.currency_exchange.set_time_price(&new_time_price_string)
            },

            BankAction::SetFlowType { new_flow_type } => {
                self.currency_exchange.set_flow_type(new_flow_type);
                Pass(())
            },

            BankAction::SetExchangeRate { from, to, rate } => {
                self.currency_exchange.set(&from, &to, rate)
            },

            // this only derives data from previously synched user data, so there is no need for syncing
            BankAction::SetRefreshedCurrencyExchange { refreshed_currency_exchange } => {
                self.currency_exchange = refreshed_currency_exchange;
                bump_version = false;
                Pass(())
            },



            // tag registry
            BankAction::SetTagRegistration { reference_tag, color } => {
                self.tag_registry.set(&reference_tag, color);
                Pass(())
            },

            BankAction::ChangeTagRegistration { old_reference_tag, new_reference_tag } => {
                self.tag_registry.change_tag(&old_reference_tag, &new_reference_tag)
            },

            BankAction::RemoveTagRegistration { reference_tag } => {
                self.tag_registry.remove(&reference_tag)
            },

            // this only derives data from previously synched user data, so there is no need for syncing
            BankAction::SetUpdatedTagRegistry { updated_tag_registry } => {
                self.tag_registry = updated_tag_registry;
                bump_version = false;
                Pass(())
            },
        };

        if result.is_pass() && bump_version { self.update_version(new_version); }
        result
    }

    /// Forces the `Bank` overwrite existing data.
    pub fn force_update(&mut self, resolution: MergeResolution) {
        self.ledger = resolution.new_ledger;
        self.sort_ledger();
        self.refilter();
        self.currency_exchange = resolution.new_currency_exchange;
        self.tag_registry = resolution.new_tag_registry;
        self.update_version(Some(resolution.new_version));
    }

    /// Creates a new `MergeResolution` based on the data already in the bank.
    /// Please note that this is only intended to be used after a proper and successful
    /// merge conflict resolution to give the server the new data after it has been locally
    /// reconciled by running automated updates on the `TagRegistry`, `CurrencyExchange`,
    /// and the like.
    #[must_use]
    pub fn pull_resolution(&self) -> MergeResolution {
        MergeResolution {
            new_version: self.get_last_revision(),
            new_ledger: self.get_ledger_copy(),
            new_tag_registry: self.tag_registry.clone(),
            new_currency_exchange: self.currency_exchange.clone(),
        }
    }

    /// Pushes a new version to the `history` whenever a save data change is made.
    /// Updates to the new version if one is supplied, or creates a new one.
    fn update_version(&mut self, new_version: Option<Uuid>) {
        match new_version {
            Some(version) => self.history.push(version),
            None => self.history.push(Uuid::new_v4()),
        }
    }



    // data retrieval and parsing
    /// Gets a copy of the `history`.
    #[must_use]
    pub fn get_history(&self) -> Vec<Uuid> {
        self.history.clone()
    }

    /// Gets the last revision from the `history`.
    /// There should always be at least one revision.
    /// 
    /// # Panics
    /// 
    /// This can panic if the `Bank`'s `history` is empty, but this should never happen. If by some chance
    /// this does happen, a simple restart should fix it.
    #[must_use]
    pub fn get_last_revision(&self) -> Uuid {
        assert!(!self.history.is_empty(), "The bank has no revision history! A simple restart will fix this...");
        self.history[self.history.len() - 1]
    }

    /// Gets the second last revision from the `history`.
    /// Returns the last revision if there is only one.
    /// 
    /// # Panics
    /// 
    /// This can panic if the `Bank`'s `history` is empty, but this should never happen. If by some chance
    /// this does happen, a simple restart should fix it.
    #[must_use]
    pub fn get_previous_revision(&self) -> Uuid {
        assert!(!self.history.is_empty(), "The bank has no revision history! A simple restart will fix this...");
        if self.history.len() <= 1 { return self.get_last_revision() }
        self.history[self.history.len() - 2]
    }
    
    /// Returns an immutable reference to the `ledger`.
    #[must_use]
    pub fn get_ledger(&self) -> &Vec<Transaction> {
        &self.ledger
    }
    
    /// Gets a copy of the `ledger`.
    /// Please note that modifying these `Transaction`s has no effect on the `Bank`'s internal `ledger`.
    #[must_use]
    pub fn get_ledger_copy(&self) -> Vec<Transaction> {
        self.ledger.clone()
    }
    
    /// Returns an immutable reference to a `Transaction`.
    #[must_use]
    pub fn get(&self, id: Uuid) -> Schrod<&Transaction> {
        for transaction in &self.ledger { // todo start searching at index = id for efficiency
            if transaction.get_id() == id {
                return Pass(transaction);
            }
        }
        
        Schrod::new_fail("Transaction could not be found!", "Bank::get()")
    }

    /// Returns a mutable reference to a `Transaction`.
    #[must_use]
    fn get_mut(&mut self, id: Uuid) -> Schrod<&mut Transaction> {
        for transaction in &mut self.ledger { // todo start searching at index = id for efficiency
            if transaction.get_id() == id {
                return Pass(transaction);
            }
        }
        
        Schrod::new_fail("Transaction could not be found!", "Bank::get_mut()")
    }

    /// Gets the `Id`s from a list of `Transaction`s.
    #[must_use]
    pub fn get_ids_from(transactions: &Vec<&Transaction>) -> Vec<Uuid> {
        transactions.iter().map(|t| t.get_id()).collect()
    }

    /// Returns a list of existing `Tag`s
    #[must_use]
    pub fn get_tags(&self) -> Vec<Tag> {
        let mut tags = Vec::new();
        for transaction in &self.ledger {
            tags.extend(transaction.tags.clone());
        }
        Tag::sorted(&tags)
    }
    
    /// Gets the `Date` of the latest `Transaction` in the ledger.
    /// If the `ledger` is empty, this returns the default `Date`.
    #[must_use]
    pub fn get_latest_date(&self) -> Date {
        self.ledger.first().map(|t| t.date).unwrap_or_default()
    }



    // filtering
    /// Gets a list of the `Transaction` `Id`s filtered by the given `Filter`.
    #[must_use]
    pub fn get_filtered_ids(&self, filter: Filters) -> Vec<Uuid> {
        self.get_filter(filter).get_filtered_ids()
    }
    
    /// Gets the `Date` of the latest `Transaction` from a given `Filter`.
    /// If the `Filter` is empty, this returns the default `Date`.
    #[must_use]
    pub fn get_latest_date_for_filter(&self, filter: Filters) -> Date {
        let filtered_ids = self.get_filter(filter).get_filtered_ids();
        
        let transactions = self.ledger.iter().filter(|t| filtered_ids.contains(&t.get_id())).collect::<Vec<_>>();

        transactions.first().map(|t| t.date).unwrap_or_default()
    }
    
    /// Returns an immutable reference to a `Filter`.
    #[must_use]
    pub fn get_filter(&self, filter: Filters) -> &Filter {
        match filter {
            Filters::Primary => &self.primary_filter,
            Filters::DeepDive1 => &self.deep_dive_1_filter,
            Filters::DeepDive2 => &self.deep_dive_2_filter,
        }
    }
    
    /// Returns a mutable reference to a `Filter`.
    #[must_use]
    pub fn get_filter_mut(&mut self, filter: Filters) -> &mut Filter {
        match filter {
            Filters::Primary => &mut self.primary_filter,
            Filters::DeepDive1 => &mut self.deep_dive_1_filter,
            Filters::DeepDive2 => &mut self.deep_dive_2_filter,
        }
    }
    
    /// Sets the `year` and `month` of each `Filter` to the latest `Date` in the `ledger`.
    pub fn init_filter_dates(&mut self) {
        let latest_date = self.get_latest_date();
        self.set_filter_year(latest_date.get_year(), Filters::Primary);
        self.set_filter_month(latest_date.get_month(), Filters::Primary);
        self.set_filter_year(latest_date.get_year(), Filters::DeepDive1);
        self.set_filter_month(latest_date.get_month(), Filters::DeepDive1);
        self.set_filter_year(latest_date.get_year(), Filters::DeepDive2);
        self.set_filter_month(latest_date.get_month(), Filters::DeepDive2);
    }
    
    /// Toggles the `mode` of the given `Filter`.
    pub fn toggle_filter_mode(&mut self, filter: Filters) {
        match filter {
            Filters::Primary => self.primary_filter.toggle_mode(&self.ledger),
            Filters::DeepDive1 => self.deep_dive_1_filter.toggle_mode(&self.ledger),
            Filters::DeepDive2 => self.deep_dive_2_filter.toggle_mode(&self.ledger),
        }
    }
    
    /// Sets the year of the given `Filter`.
    pub fn set_filter_year(&mut self, year: u32, filter: Filters) {
        match filter {
            Filters::Primary => self.primary_filter.set_year(year, &self.ledger),
            Filters::DeepDive1 => self.deep_dive_1_filter.set_year(year, &self.ledger),
            Filters::DeepDive2 => self.deep_dive_2_filter.set_year(year, &self.ledger),
        }
    }
    
    /// Clears the year of the given `Filter`.
    pub fn clear_filter_year(&mut self, filter: Filters) {
        match filter {
            Filters::Primary => self.primary_filter.clear_year(&self.ledger),
            Filters::DeepDive1 => self.deep_dive_1_filter.clear_year(&self.ledger),
            Filters::DeepDive2 => self.deep_dive_2_filter.clear_year(&self.ledger),
        }
    }
    
    /// Sets the `Month` of the given `Filter`.
    pub fn set_filter_month(&mut self, month: Months, filter: Filters) {
        match filter {
            Filters::Primary => self.primary_filter.set_month(month, &self.ledger),
            Filters::DeepDive1 => self.deep_dive_1_filter.set_month(month, &self.ledger),
            Filters::DeepDive2 => self.deep_dive_2_filter.set_month(month, &self.ledger),
        }
    }
    
    /// Clears the `Month` of the given `Filter`.
    pub fn clear_filter_month(&mut self, filter: Filters) {
        match filter {
            Filters::Primary => self.primary_filter.clear_month(&self.ledger),
            Filters::DeepDive1 => self.deep_dive_1_filter.clear_month(&self.ledger),
            Filters::DeepDive2 => self.deep_dive_2_filter.clear_month(&self.ledger),
        }
    }
    
    /// Adds a given `Tag` to the given `Filter`.
    pub fn add_filter_tag(&mut self, tag: &Tag, filter: Filters) {
        match filter {
            Filters::Primary => self.primary_filter.add_tag(tag, &self.ledger),
            Filters::DeepDive1 => self.deep_dive_1_filter.add_tag(tag, &self.ledger),
            Filters::DeepDive2 => self.deep_dive_2_filter.add_tag(tag, &self.ledger),
        }
    }
    
    /// Removes a given `Tag` from the given `Filter`.
    pub fn remove_filter_tag(&mut self, tag: &Tag, filter: Filters) {
        match filter {
            Filters::Primary => self.primary_filter.remove_tag(tag, &self.ledger),
            Filters::DeepDive1 => self.deep_dive_1_filter.remove_tag(tag, &self.ledger),
            Filters::DeepDive2 => self.deep_dive_2_filter.remove_tag(tag, &self.ledger),
        }
    }
    
    /// Clears all `Tag`s in the given `Filter`.
    pub fn clear_filter_tags(&mut self, filter: Filters) {
        match filter {
            Filters::Primary => self.primary_filter.clear_tags(&self.ledger),
            Filters::DeepDive1 => self.deep_dive_1_filter.clear_tags(&self.ledger),
            Filters::DeepDive2 => self.deep_dive_2_filter.clear_tags(&self.ledger),
        }
    }
    
    /// Checks if the given `Tag` is filtered by the given `Filter`.
    #[must_use]
    pub fn is_tag_filtered(&self, tag: &Tag, filter: Filters) -> bool {
        match filter {
            Filters::Primary => self.primary_filter.is_tag_filtered(tag),
            Filters::DeepDive1 => self.deep_dive_1_filter.is_tag_filtered(tag),
            Filters::DeepDive2 => self.deep_dive_2_filter.is_tag_filtered(tag),
        }
    }
    
    /// Adds a given search term of the given `Filter`.
    pub fn add_filter_search_term(&mut self, term: &str, filter: Filters) {
        match filter {
            Filters::Primary => self.primary_filter.add_search_term(term, &self.ledger),
            Filters::DeepDive1 => self.deep_dive_1_filter.add_search_term(term, &self.ledger),
            Filters::DeepDive2 => self.deep_dive_2_filter.add_search_term(term, &self.ledger),
        }
    }
    
    /// Removes a given search term of the given `Filter`.
    pub fn remove_filter_search_term(&mut self, term: &str, filter: Filters) {
        match filter {
            Filters::Primary => self.primary_filter.remove_search_term(term, &self.ledger),
            Filters::DeepDive1 => self.deep_dive_1_filter.remove_search_term(term, &self.ledger),
            Filters::DeepDive2 => self.deep_dive_2_filter.remove_search_term(term, &self.ledger),
        }
    }
    
    /// Clears all search terms of the given `Filter`.
    pub fn clear_filter_search_terms(&mut self, filter: Filters) {
        match filter {
            Filters::Primary => self.primary_filter.clear_search_terms(&self.ledger),
            Filters::DeepDive1 => self.deep_dive_1_filter.clear_search_terms(&self.ledger),
            Filters::DeepDive2 => self.deep_dive_2_filter.clear_search_terms(&self.ledger),
        }
    }

    /// Makes sure that all filtered `Tag`s exist.
    pub fn verify_filtered_tags(&mut self) {
        let tags = self.get_tags();
        self.get_filter_mut(Filters::Primary).verify_filtered_tags(&tags);
        self.get_filter_mut(Filters::DeepDive1).verify_filtered_tags(&tags);
        self.get_filter_mut(Filters::DeepDive2).verify_filtered_tags(&tags);
        self.refilter();
    }
    
    /// Refilters the `Transaction`s in the three `Bank`'s `Filter`s.
    fn refilter(&mut self) {
        self.sort_ledger();
        self.primary_filter.filter(&self.ledger);
        self.deep_dive_1_filter.filter(&self.ledger);
        self.deep_dive_2_filter.filter(&self.ledger);
    }
}



/// Enumerates the different states that an `ExchangeRate` can be in.
#[derive(Debug, Copy, Clone, PartialEq, Serialize, Deserialize)]
pub enum ExchangeRateStatus {
    Valid,
    Warning,
    Invalid,
}



/// Defines an exchange rate for converting different `Currency`s.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExchangeRate {
    /// The starting `Currency`.
    from_currency_string: String,
    /// The target `Currency`.
    to_currency_string: String,
    /// The conversion multiplier.
    rate: Decimal,
    /// The `Date` the `ExchangeRate` was last updated.
    date: Date,
    /// The status of the `ExchangeRate`.
    status: ExchangeRateStatus,
    /// Tracks the state of a new rate as it is being added.
    pub new_rate_string: String,
}
impl ExchangeRate {
    /// Gets the `String` for the starting `Currency`.
    #[must_use]
    pub fn get_from(&self) -> &str {
        &self.from_currency_string
    }

    /// Gets the `String` for the target `Currency`.
    #[must_use]
    pub fn get_to(&self) -> &str {
        &self.to_currency_string
    }

    /// Gets the conversion rate as a `Decimal`.
    #[must_use]
    pub fn get_rate(&self) -> Decimal {
        self.rate
    }

    /// Gets the `Date` the `ExchangeRate` was last updated.
    #[must_use]
    pub fn get_date(&self) -> Date {
        self.date
    }

    /// Gets the status of the `ExchangeRate`.
    #[must_use]
    pub fn get_status(&self) -> ExchangeRateStatus {
        self.status
    }

    /// Gets the age of the `ExchangeRate` in days.
    #[must_use]
    pub fn get_age(&self) -> usize {
        let today_result = Date::today();
        match today_result {
            Schrod::Pass(today) => today.get_days_between(self.date),
            Schrod::Fail(_) => 999,
        }
    }
    
    /// Creates a new `ExchangeRate`.
    #[must_use]
    fn new(from: &str, to: &str, rate: Decimal, date: Date) -> ExchangeRate {
        let mut exchange_rate = ExchangeRate {
            from_currency_string: from.to_uppercase(),
            to_currency_string: to.to_uppercase(),
            rate,
            date,
            status: ExchangeRateStatus::Invalid,
            new_rate_string: String::new(),
        };
        exchange_rate.validate();
        exchange_rate
    }

    /// Returns whether the `ExchangeRate` is valid.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.rate > Decimal::from(0)
    }

    /// Returns whether the `ExchangeRate` is fresh (within the last 30 days).
    #[must_use]
    pub fn is_fresh(&self) -> bool {
        self.get_age() <= 30
    }

    /// Returns whether the `new_rate_string` can parsed into a valid `Decimal` rate.
    #[must_use]
    pub fn is_new_rate_string_valid(&self) -> bool {
        let f64_result = self.new_rate_string.parse::<f64>();
        match f64_result {
            Ok(f64) => {
                let decimal_result = Decimal::from_f64(f64);
                match decimal_result {
                    Some(decimal) => decimal > Decimal::from(0),
                    _ => false,
                }
            },
            _ => false,
        }
    }

    /// Validates the `ExchangeRate` (sets `is_valid` and `is_fresh`).
    fn validate(&mut self) {
        self.status = if !self.is_valid() { ExchangeRateStatus::Invalid }
        else if !self.is_fresh() { ExchangeRateStatus::Warning }
        else { ExchangeRateStatus::Valid };
    }

    /// Returns whether the `ExchangeRate` has an unused currency based on the given list of used currencies.
    /// Please note that the list of used currencies must be capitalized.
    #[must_use]
    fn has_unused_currency(&self, used_currencies: &[String]) -> bool {
        !used_currencies.contains(&self.to_currency_string) || !used_currencies.contains(&self.from_currency_string)
    }
}



/// Holds all the `ExchangeRate`s used by the `Bank` and how old they are.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurrencyExchange {
    /// The `Currency` to use when none are specified.
    main_currency_string: String,
    /// The time price (dollars earned per hour).
    /// This is based on the idea that money can be represented as time since money is earned from time spent.
    time_price: Decimal,
    /// Determines how to display `CashFlow`s.
    flow_type: FlowTypes,
    /// The list of `ExchangeRate`s used by the `CurrencyExchange`.
    rates: Vec<ExchangeRate>,
}
impl Default for CurrencyExchange {
    fn default() -> CurrencyExchange {
        CurrencyExchange { main_currency_string: "USD".to_string(), flow_type: FlowTypes::Collected, time_price: Decimal::from(1), rates: Vec::new() }
    }
}
impl CurrencyExchange {
    /// Gets the main `Currency` of the `CurrencyExchange`.
    #[must_use]
    pub fn get_main_currency(&self) -> &'static Currency {
        let currency_result = Schrod::from_option(iso::find(&self.main_currency_string), "Failed to find main currency set in CurrencyExchange!", "CurrencyExchange::get_main_currency()");
        currency_result.wont_fail("These are guaranteed to be real currencies.", "CurrencyExchange::get_main_currency()")
    }
    
    /// Sets the main `Currency` of the `CurrencyExchange`.
    #[must_use]
    fn set_main_currency(&mut self, new_currency_string: &str) -> Schrod<()> {
        if Transaction::can_parse_to_currency(new_currency_string) {
            self.main_currency_string = new_currency_string.to_uppercase();
            Pass(())
        }
        else {
            Schrod::new_fail(&format!("Cannot find currency {new_currency_string}!"), "CurrencyExchange::set_main_currency()")
                .fail("Failed to set main currency.", "CurrencyExchange::set_main_currency()")
        }
    }

    /// Gets the time price.
    #[must_use]
    pub fn get_time_price(&self) -> Decimal {
        self.time_price
    }
    
    /// Sets the time price from a string.
    #[must_use]
    fn set_time_price(&mut self, time_price_string: &str) -> Schrod<()> {
        let decimal_result = Schrod::from_result(time_price_string.parse::<Decimal>(), "Failed to convert time price string to Decimal!", "CurrencyExchange::set_time_price()");
        if decimal_result.is_fail() {
            return decimal_result
                .convert("CurrencyExchange::set_time_price()")
                .fail("Failed to set time price.", "CurrencyExchange::set_time_price()")
        }
        let time_price = decimal_result.wont_fail("This is past an is_guard clause.", "CurrencyExchange::set_time_price()");
        
        if time_price <= Decimal::ZERO {
            return Schrod::new_fail("Time price must be greater than zero.", "CurrencyExchange::set_time_price()")
                .fail("Failed to set time price.", "CurrencyExchange::set_time_price()")
        }
        
        self.time_price = time_price;
        Pass(())
    }
    
    /// Returns whether the given time price string is valid.
    #[must_use]
    pub fn is_time_price_string_valid(time_price_string: &str) -> bool {
        let decimal_result = time_price_string.parse::<Decimal>();
        match decimal_result {
            Ok(decimal) => decimal > Decimal::ZERO,
            Err(_) => false,
        }
    }

    /// Converts the given `Value` to a time price.
    #[must_use]
    pub fn as_time_price(&self, value: &Value) -> Schrod<Decimal> {
        let unified_result = self.convert(value.amount(), value.currency(), self.get_main_currency());
        if unified_result.is_fail() {
            return unified_result
                .convert("CurrencyExchange::as_time_price()")
                .fail("Failed to convert value to main currency.", "CurrencyExchange::as_time_price()")
                .silence("CurrencyExchange::as_time_price()")
        }
        Pass(unified_result.wont_fail("This is past an is_fail() guard clause.", "CurrencyExchange::as_time_price()") / self.time_price)
    }

    /// Converts the given `Decimal` value to a time price.
    /// Please note that this assumes that the `Decimal` value is in the main currency.
    #[must_use]
    pub fn as_time_price_from_decimal(&self, decimal: Decimal) -> Decimal {
        decimal / self.time_price
    }

    /// Converts the given `Decimal` value to a time price formatted `String`.
    #[must_use]
    pub fn as_time_price_string(value: Decimal) -> String {
        if value.abs() >= Decimal::from(1) { format!("{value:.2} hours") }
        else { format!("{:.0} minutes", value * Decimal::from(60)) }
    }
    
    /// Gets the flow type.
    #[must_use]
    pub fn get_flow_type(&self) -> FlowTypes {
        self.flow_type
    }
    
    /// Sets the flow type.
    fn set_flow_type(&mut self, new_type: FlowTypes) {
        self.flow_type = new_type;
    }
    
    /// Gets immutable references to the `ExchangeRate`s used by the `CurrencyExchange`.
    #[must_use]
    pub fn get_rates(&self) -> &[ExchangeRate] {
        &self.rates
    }
    
    /// Gets an immutable reference to an `ExchangeRate`.
    #[must_use]
    pub fn get(&self, from: &str, to: &str) -> Option<&ExchangeRate> {
        self.rates.iter().find(|rate| rate.from_currency_string.to_uppercase() == from.to_uppercase() && rate.to_currency_string.to_uppercase() == to.to_uppercase())
    }
    
    /// Gets a mutable reference to an `ExchangeRate`.
    #[must_use]
    pub fn get_mut(&mut self, from: &str, to: &str) -> Option<&mut ExchangeRate> {
        self.rates.iter_mut().find(|rate| rate.from_currency_string.to_uppercase() == from.to_uppercase() && rate.to_currency_string.to_uppercase() == to.to_uppercase())
    }
    
    /// Sets an `ExchangeRate`.
    #[must_use]
    fn set(&mut self, from: &str, to: &str, rate: Decimal) -> Schrod<()> {
        let today_result = Date::today();
        if today_result.is_fail() {
            return today_result
                .convert("CurrencyExchange::set()")
                .fail("Failed to set exchange rate.", "CurrencyExchange::set()");
        }
        let today = today_result.wont_fail("This is past an is_guard clause.", "CurrencyExchange::set()");
        
        let exchange_rate_option = self.get_mut(from, to);
        if let Some(exchange_rate) = exchange_rate_option {
            exchange_rate.rate = rate;
            exchange_rate.new_rate_string = String::new();
            exchange_rate.date = today;
            exchange_rate.validate();
        }
        
        else {
            let exchange_rate = ExchangeRate::new(from, to, rate, today);
            self.rates.push(exchange_rate);
        }
        
        Pass(())
    }

    /// Converts one `Currency` to another.
    #[must_use]
    pub fn convert(&self, value: &Decimal, from: &Currency, to: &Currency) -> Schrod<Decimal> {
        let from_str = from.to_string();
        let to_str = to.to_string();
        if from_str == to_str { return Pass(*value) }
        
        let rate_result = Schrod::from_option(self.get(&from_str, &to_str), &format!("Cannot find saved exchange rate on disc for {from_str} -> {to_str}"), "CurrencyExchange::convert()");
        if rate_result.is_fail() {
            return rate_result
                .convert("CurrencyExchange::convert()")
                .fail(&format!("Failed to change values from {from_str} -> {to_str}."), "CurrencyExchange::convert()")
                .silence("CurrencyExchange::convert()")
        }

        let rate = rate_result.wont_fail("This is past an is_fail() guard clause.", "CurrencyExchange::convert()");
        Pass(value * rate.rate)
    }

    /// Updates all `ExchangeRate`s for the `Currency`s used by the `Bank` (sourced from a duplicate `ledger`).
    #[must_use]
    pub fn refresh(&mut self, transactions: Vec<Transaction>) -> Schrod<()> {
        // collecting the currencies used
        let mut currencies_used = Vec::new();
        for transaction in transactions {
            let currency = transaction.value.currency().to_string().to_uppercase();
            if !currencies_used.contains(&currency) { currencies_used.push(currency); }
        }
        if !currencies_used.contains(&self.get_main_currency().to_string().to_uppercase()) { currencies_used.push(self.get_main_currency().to_string().to_uppercase()); }

        // removing unnecessary exchange rates
        self.rates.retain(|r| !r.has_unused_currency(&currencies_used));

        // adding necessary exchange rates
        for from in &currencies_used {
            for to in &currencies_used {
                if from == to { continue; }
                let from_str = from.clone();
                let to_str = to.clone();

                if self.get(&from_str, &to_str).is_none() {
                    let set_result = self.set(&from_str, &to_str, Decimal::from(0));
                    if set_result.is_fail() {
                        return set_result
                            .convert("CurrencyExchange::refresh()")
                            .fail("Failed to refresh exchange rate for {from_str} -> {to_str}", "CurrencyExchange::refresh()")
                    }
                }
            }
        }

        // validates the exchange rates
        for rate in &mut self.rates {
            rate.validate();
        }

        // Returns a Pass
        Pass(())
    }
}



/// Holds a list of `Tag`s with their bound colors.
/// This registry holds no duplicate `Tag`s.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TagRegistry {
    /// The list of `TagRegistration`s.
    registry: Vec<TagRegistration>,
}
impl Default for TagRegistry {
    /// Creates a new default `TagRegistry` object.
    fn default() -> TagRegistry {
        TagRegistry::new()
    }
}
impl TagRegistry {
    // initializing
    /// Creates a new `TagRegistry`.
    #[must_use]
    fn new() -> TagRegistry {
        TagRegistry { registry: Vec::new() }
    }



    // management
    /// Sets a `TagRegistration`.
    /// If the `Tag` does not exist in the `registry`, a new `TagRegistration` is created.
    /// If the `Tag` does exist in the `registry`, the existing `TagRegistration` is edited.
    fn set(&mut self, reference_tag: &Tag, color: MaterialColors) {
        if let Some(registration) = self.get_registration_mut(reference_tag) {
            registration.edit_color(color);
        }
        else {
            self.registry.push(TagRegistration::new(reference_tag.clone(), color));
        }
    }

    /// Edits an existing `Tag` in the `registry`.
    #[must_use]
    fn change_tag(&mut self, reference_tag: &Tag, new_tag: &Tag) -> Schrod<()> {
        if let Some(registration) = self.get_registration_mut(reference_tag) {
            registration.edit_tag(new_tag.clone());
            Pass(())
        }
        else { Schrod::new_fail("Failed to get Tag Registration to edit!", "TagRegistry::change_tag()") }
    }

    /// Removes a `Tag` from the `registry`.
    fn remove(&mut self, reference_tag: &Tag) -> Schrod<()>{
        self.registry.retain(|reg| &reg.tag != reference_tag);
        
        for i in 0..self.registry.len() {
            let registration = &mut self.registry[i];
            if &registration.tag == reference_tag {
                self.registry.remove(i);
                return Pass(());
            }
        }
        
        Schrod::new_fail("Tag could not be found!", "TagRegistry::remove()")
            .fail("Failed to remove Tag Registration.", "TagRegistry::remove()")
    }
    
    /// Updates the `registry` to match the given `Tag`s, removing unnecessary `TagRegistration`s and adding unregistered `Tag`s.
    pub fn update_registry(&mut self, tags: Vec<Tag>) {
        // remove unnecessary registrations
        let mut unnecessary_registrations = Vec::new();
        for registration in &self.registry {
            if !tags.contains(&registration.tag) { unnecessary_registrations.push(registration.clone()); }
        }
        for registration in unnecessary_registrations {
            self.remove(&registration.tag);
        }
        
        // adds unregistered tags
        let mut unregistered_tags = Vec::new();
        for tag in tags {
            if self.get_registration(&tag).is_none() { unregistered_tags.push(tag); }
        }
        for tag in unregistered_tags {
            self.set(&tag, MaterialColors::Unavailable);
        }
    }



    // data retrieval and parsing
    /// Returns a mutable reference to a `TagRegistration` if it exists, else `None`.
    #[must_use]
    fn get_registration_mut(&mut self, reference_tag: &Tag) -> Option<&mut TagRegistration> {
        for registration in &mut self.registry {
            if registration.tag == *reference_tag { return Some(registration) }
        }
        None
    }

    /// Returns an immutable reference to a `TagRegistration` if it exists, else `None`.
    #[must_use]
    fn get_registration(&self, reference_tag: &Tag) -> Option<&TagRegistration> {
        for registration in &self.registry {
            if registration.tag == *reference_tag { return Some(registration) }
        }
        None
    }

    /// Returns the color of a `Tag`.
    /// If the `Tag` does not exist, a default color is returned.
    #[must_use]
    pub fn get(&self, reference_tag: &Tag) -> MaterialColors {
        if let Some(registration) = self.get_registration(reference_tag) {
            return registration.color()
        }
        MaterialColors::Unavailable
    }

    /// Returns a list of all the `Tag`s that have a given color.
    #[must_use]
    pub fn get_tags_for_color(&self, color: MaterialColors) -> Vec<Tag> {
        let mut tags = Vec::new();
        for registration in &self.registry {
            if registration.color == color { tags.push(registration.tag.clone()) }
        }
        tags
    }
    

    /// Returns a list of all `Tag`s.
    #[must_use]
    pub fn get_all_tags(&self) -> Vec<Tag> {
        self.registry.iter().map(|reg| reg.tag.clone()).collect()
    }
}



/// Holds a registration of a unique `Tag` with a `MaterialColor`.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
struct TagRegistration {
    /// The unique `Tag`.
    tag: Tag,
    /// The color of the `Tag`.
    color: MaterialColors,
}
impl TagRegistration {
    // initializing
    /// Creates a new `TagRegistration`.
    #[must_use]
    fn new(tag: Tag, color: MaterialColors) -> TagRegistration {
        TagRegistration { tag, color }
    }



    // management
    /// Edits the `Tag` of the `TagRegistration`.
    fn edit_tag(&mut self, new_tag: Tag) {
        self.tag = new_tag;
    }

    /// Edits the `color` of the `TagRegistration`.
    fn edit_color(&mut self, new_color: MaterialColors) {
        self.color = new_color;
    }



    // data retrieval and parsing
    /// Returns the `color` of the `TagRegistration`.
    #[must_use]
    fn color(&self) -> MaterialColors {
        self.color
    }
}