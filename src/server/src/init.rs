use nexus::{data::{paths, save_data::{SaveData, SaveDataType}, tooling::Platforms}, standard::bank::{Bank, CurrencyExchange, TagRegistry}};
use schrod::Schrod::{self, Fail, Pass};

/// Loads `Bank` `SaveData`.
#[must_use]
pub fn load_bank() -> Bank {
    // getting the save data
    let bank_save_data_result = if paths::does_file_exist(SaveDataType::BankData, Platforms::Server) {
        SaveData::load(SaveDataType::BankData, Platforms::Server)
    }
    else {
        Pass(SaveData::empty(SaveDataType::BankData))
    };

    // exiting if there there was a loading failure
    if bank_save_data_result.is_fail() {
        tracing::error!("Failed to load Bank! Refusing to start so saved data is not overwritten.");
        for er in &bank_save_data_result.results() { tracing::error!("{er}"); }
        std::process::exit(1);
    }
    let save_data = bank_save_data_result.wont_fail("This is past an is_fail() guard clause.", "load_bank()");

    // loading the bank data
    let history;
    let transactions;
    let currency_exchange;
    let tag_registry;
    
    #[allow(clippy::single_match_else)]
    match save_data {
        SaveData::BankData { history: loaded_history, transactions: loaded_transactions, currency_exchange: loaded_currency_exchange, tag_registry: loaded_tag_registry } => {
            history = loaded_history;
            transactions = loaded_transactions;
            currency_exchange = loaded_currency_exchange;
            tag_registry = loaded_tag_registry;
        }
        _ => {
            history = Vec::new();
            transactions = Vec::new();
            currency_exchange = CurrencyExchange::default();
            tag_registry = TagRegistry::default();
        }
    }
    
    // creating the bank
    let mut bank = Bank::default();
    bank.init(history, transactions, currency_exchange, tag_registry);
    bank
}