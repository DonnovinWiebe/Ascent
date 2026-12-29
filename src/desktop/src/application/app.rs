use beachstone_core::materials::coloring::{MaterialColor, MaterialTheme};
use beachstone_core::materials::material::{Depth, Material};
use beachstone_core::materials::traits::{PageProvider, ThemeProvider};
use beachstone_iced::components::options::{ButtonShape, DatePickerMode};
use beachstone_iced::components::sizing::{Spacing, TextSize};
use beachstone_iced::tooling::generate_iced_palette;
use beachstone_iced::widgets::compound::BasicPageHeader;
use beachstone_iced::widgets::standard::{Button, Text, Widget};
use iced::keyboard::key::Named;
use iced::widget::operation::{focus_next, focus_previous};
use iced::widget::stack;
use iced::widget::row;
use iced_font_awesome::fa_icon_solid as icon;
use iced::{Element, Event, Subscription, Task, Theme, event, keyboard};
use iced::widget::text_editor::Content;
use nexus::data::paths;
use nexus::data::tooling::Platforms;
use nexus::standard::sync::{Client, client_controller, ClientRequest, ComPrint, DEFAULT_ROUTE};
use nexus::standard::version_control::MergeResolutionBuilder;
use rust_decimal::Decimal;
use rust_decimal::prelude::FromPrimitive;
use nexus::crypto::bit_bank::BitBank;
use crate::application::signal::{AddTransactionSignal, EditTransactionSignal, FilterSignal, GeneralSignal, KeybindSignal, MergeConflictSignal, SaveDataSignal, SettingsSignal, Signal, TagRegistrySignal, TransactionsPageSignal, TrendsSignal};
use crate::application::state::{AppState, BankState, BitWalletState, ConnectionState, FilterState, RingChartsState, SaveState, SettingsState, TagRegistrationSlipStateManager, TransactionState, TrendsState};
use crate::pages::confirm_import_page::confirm_import_page;
use crate::pages::confirm_legacy_import_page::confirm_legacy_import_page;
use crate::pages::help_page::{help_button, help_page};
use crate::pages::merge_conflict_page::{build_resolution_button, merge_conflict_page};
use crate::pages::minor_errors_page::minor_errors_page;
use crate::pages::settings_page::settings_page;
use crate::pages::sync_page::{go_back_to_settings_button, sync_page};
use crate::pages::transaction_management_pages::{add_transaction_page, edit_transaction_page};
use crate::pages::transactions_page::transactions_page;
use crate::pages::tag_registry_page::tag_registry_page;
use crate::pages::critical_errors_page::critical_errors_page;
use crate::pages::trends_page::trends_page;
use crate::pages::warnings_page::{warning_flag_button, warnings_page};
use crate::ui::sync_ui::server_notification;
use nexus::standard::bank::{Bank, CurrencyExchange, Filters, TagRegistry};
use nexus::standard::parse::CashFlow;
use crate::ui::ring_parse::{FlowDirections, RingParse};
use nexus::data::legacy::load_legacy_from;
use nexus::standard::transaction::{Date, Tag, Transaction};
use schrod::Schrod;
use schrod::Schrod::{Pass, Fail};
use crate::ui::trend_parse::TrendParse;
use iced::futures::SinkExt;
use iced::futures::channel::mpsc::Sender;
use nexus::data::save_data::{SaveData, SaveDataType};
use nexus::standard::bank::BankAction;

/// The available pages in the `App`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pages {
    Transactions,
    AddingTransaction,
    EditingTransaction,
    Trends,
    TagRegistry,
    //BitWallets,
    //AddingBitWallet,
    //EditingBitWallet,
    Settings,
    ConfirmImport,
    ConfirmLegacyImport,
    SyncSettings,
    WarningsPage,
    MinorErrorsPage,
    MergeConflictPage,
}
impl Pages {
    /// Returns the name for a given `Page`.
    #[must_use]
    pub fn name(&self) -> String {
        match self {
            Pages::Transactions => { "Transactions".to_string() }
            Pages::AddingTransaction => { "Adding Transaction".to_string() }
            Pages::EditingTransaction => { "Editing Transaction".to_string() }
            Pages::Trends => { "Trends".to_string() }
            Pages::TagRegistry => { "Tag Registry".to_string() }
            //Pages::BitWallets => { "Bit Wallets".to_string() }
            //Pages::AddingBitWallet => { "Adding Bit Wallet".to_string() }
            //Pages::EditingBitWallet => { "Editing Bit Wallet".to_string() }
            Pages::Settings => { "Settings".to_string() }
            Pages::ConfirmImport => { "Confirm Import".to_string() }
            Pages::ConfirmLegacyImport => { "Confirm Legacy Import".to_string() }
            Pages::SyncSettings => { "Sync Settings".to_string() }
            Pages::WarningsPage => { "Warnings".to_string() }
            Pages::MinorErrorsPage => { "Minor Errors".to_string() }
            Pages::MergeConflictPage => { "Merge Conflict".to_string() }
        }
    }
    
    /// Returns the icon name for a given `Page`.
    #[must_use]
    pub fn icon_name(&self) -> String {
        match self {
            Pages::Transactions => "money-bill".to_string(),
            Pages::AddingTransaction => "plus".to_string(),
            Pages::EditingTransaction => "pencil".to_string(),
            Pages::Trends => "arrow-trend-up".to_string(),
            Pages::TagRegistry => "tags".to_string(),
            //Pages::BitWallets => "bitcoin-sign".to_string(),
            //Pages::AddingBitWallet => { "plus".to_string() }
            //Pages::EditingBitWallet => { "pencil".to_string() }
            Pages::Settings => "gear".to_string(),
            Pages::ConfirmImport | Pages::ConfirmLegacyImport => "file-import".to_string(),
            Pages::SyncSettings => "arrows-rotate".to_string(),
            Pages::WarningsPage => "triangle-exclamation".to_string(),
            Pages::MinorErrorsPage => "circle-exclamation".to_string(),
            Pages::MergeConflictPage => "code-merge".to_string(),
        }
    }

    /// Returns the list of selectable `Page`s.
    #[must_use]
    pub fn page_pointers<'a>(app: &'a App) -> Vec<Element<'a, Signal>> {
        let regular_pages = vec![
            Pages::Transactions,
            Pages::Trends,
            Pages::TagRegistry,
            Pages::Settings,
        ];
        
        let developer_pages = vec![
            Pages::Transactions,
            Pages::Trends,
            Pages::TagRegistry,
            //Pages::BitWallets,
            Pages::Settings,
        ];

        let pages = if app.get_app_state().developer_mode() { developer_pages } else { regular_pages };
        
        let mut page_pionters: Vec<_> = pages
            .into_iter()
            .map(|page| Pages::page_pointer(app, &page.name(), &page.icon_name(), app.app_state.page() == page, Signal::GeneralSignal(GeneralSignal::ChangePageTo(page)), true))
            .collect();
        page_pionters.push(help_button(app));
        page_pionters
    }
    
    /// A button that navigates to a specific page.
    #[must_use]
    fn page_pointer<'a, Signal: Clone + 'a>(
        app: &'a impl ThemeProvider,
        page_name: &str,
        page_icon: &str,
        is_selected: bool,
        on_press: Signal,
        is_active: bool,
    ) -> Element<'a, Signal> {
        let color = if is_selected { MaterialColor::accent(app.material_theme()) }
        else { MaterialColor::CardContent };

        Button::new()
            .material(Material::Plastic)
            .depth(Depth::Proud)
            .color(color)
            .shape(ButtonShape::Wide)
            .is_active(is_active)
            .signal(on_press)
            .content(
                row![
                    icon(page_icon),
                    Text::new(page_name)
                        .size(TextSize::Interactable)
                        .color(MaterialColor::StrongText)
                        .build(app),
                ]
                .spacing(Spacing::Large.size())
                .into(),
            )
            .build(app)
    }
}



/// The central application container.
/// This holds the `Bank` and all ui/ux state information.
#[allow(clippy::struct_excessive_bools)] // This is more ergonomic than using enums for bool flags.
#[allow(clippy::struct_field_names)]
pub struct App {
    app_state: AppState,
    save_state: SaveState,
    settings_state: SettingsState,
    
    bank: Bank,
    bank_state: BankState,
    new_transaction_state: TransactionState,
    edit_transaction_state: TransactionState,
    tag_registry_slip_state_manager: TagRegistrationSlipStateManager,
    filter_state: FilterState,
    ring_chart_state: RingChartsState,
    trends_state: TrendsState,

    bit_bank: BitBank,
    new_bit_wallet_state: BitWalletState,
    edit_bit_wallet_state: BitWalletState,
}
impl PageProvider for App {
    fn page_name(&self) -> String { self.app_state.page().name() }
    
    fn page_icon(&self) -> String { self.app_state.page().icon_name() }
}
impl ThemeProvider for App {
    fn material_theme(&self) -> MaterialTheme { self.app_state.material_theme_beachstone() }
}
impl Client for App {
    fn bank(&self) -> &Bank { &self.bank }

    fn log_good(&mut self) {
        self.app_state.update_connection_state(ConnectionState::Good);
    }
    
    fn log_error(&mut self, error: Schrod<()>) {
        self.app_state.update_connection_state(ConnectionState::Error);
        for log in error.results() { tracing::error!("{log}"); }
    }

    fn log_unauthorized(&mut self) {
        self.app_state.update_connection_state(ConnectionState::Unauthorized);
    }

    fn log_incompatible_api(&mut self) {
        self.app_state.update_connection_state(ConnectionState::Incompatible);
    }

    fn log_next_request(&mut self, request: ClientRequest) {
        self.app_state.log_request(request);
    }
    
    fn log_start_merge_conflict(&mut self, server_ledger: Vec<Transaction>, server_tag_registry: TagRegistry, server_currency_exchange: CurrencyExchange) {
        // exits early if there is already a merge conflict in progress
        if self.app_state.merge_resolution_builder().is_some() { return; }
        
        let merge_resolution_builder = MergeResolutionBuilder::new(
            self.bank.get_ledger_copy(),
            server_ledger,
            self.bank.tag_registry.clone(),
            server_tag_registry,
            self.bank.currency_exchange.clone(),
            server_currency_exchange,
        );

        self.app_state.update_merge_resolution_bulder(Some(merge_resolution_builder));
        self.app_state.update_page(Pages::MergeConflictPage);
    }
}
impl App {
    // initializing
    /// Creates a new `App`.
    #[allow(clippy::too_many_lines)]
    pub fn new() -> (App, Task<Signal>) {
        // loading failure tracking
        let mut loaded_successfully = true;
        let mut initializing_failures = Vec::<Schrod<()>>::new();
        
        // general failure tracking
        let mut general_failures = Vec::<Schrod<()>>::new();
        
        // getting the save data
        let preferences_save_data_result = if paths::does_file_exist(SaveDataType::Preferences, Platforms::Desktop) {
            let result = SaveData::load(SaveDataType::Preferences, Platforms::Desktop);
            if result.is_fail() {
                loaded_successfully = false;
                initializing_failures.push(result.convert("App::new()").clone());
            }
            result
        }
        else { Pass(SaveData::empty(SaveDataType::Preferences)) };
        
        let auth_save_data_result = if paths::does_file_exist(SaveDataType::AuthData, Platforms::Desktop) {
            let result = SaveData::load(SaveDataType::AuthData, Platforms::Desktop);
            if result.is_fail() {
                loaded_successfully = false;
                initializing_failures.push(result.convert("App::new()").clone());
            }
            result
        }
        else { Pass(SaveData::empty(SaveDataType::AuthData)) };
        
        let bank_save_data_result = if paths::does_file_exist(SaveDataType::BankData, Platforms::Desktop) {
            let result = SaveData::load(SaveDataType::BankData, Platforms::Desktop);
            if result.is_fail() {
                loaded_successfully = false;
                initializing_failures.push(result.convert("App::new()").clone());
            }
            result
        }
        else { Pass(SaveData::empty(SaveDataType::BankData)) };

        // loading the preferences
        let theme;
        let developer_mode;
        let sync;
        let server_address;
        match preferences_save_data_result {
            Pass(preferences) => {
                #[allow(clippy::single_match_else)]
                match preferences {
                    SaveData::Preferences { theme: loaded_theme, sync: loaded_sync, server_address: loaded_server_address,developer_mode: loaded_developer_mode } => {
                        theme = loaded_theme;
                        sync = loaded_sync;
                        server_address = loaded_server_address;
                        developer_mode = loaded_developer_mode;
                    }
                    _ => {
                        theme = MaterialTheme::default();
                        sync = false;
                        server_address = String::new();
                        developer_mode = false;
                    }
                }
            }

            Fail(_) => {
                theme = MaterialTheme::default();
                sync = false;
                server_address = String::new();
                developer_mode = false;
            }
        }

        // loading the auth data
        let token;
        match auth_save_data_result {
            Pass(auth_data) => {
                match auth_data {
                    SaveData::AuthData { token: loaded_token } => { token = loaded_token; }
                    _ => { token = String::new(); }
                }
            }

            Fail(_) => { token = String::new(); }
        }
        
        // loading the bank data
        let history;
        let transactions;
        let currency_exchange;
        let tag_registry;
        match bank_save_data_result {
            Pass(bank_data) => {
                #[allow(clippy::single_match_else)]
                match bank_data {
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
            }

            Fail(_) => {
                history = Vec::new();
                transactions = Vec::new();
                currency_exchange = CurrencyExchange::default();
                tag_registry = TagRegistry::default();
            }
        }
        
        // loading the bank
        let mut bank = Bank::default();
        bank.init(history, transactions, currency_exchange, tag_registry);
        let tags = bank.get_tags();
        
        // bank display state
        let cash_flow_result = CashFlow::new(&bank, &bank.get_filtered_ids(Filters::Primary));
        if cash_flow_result.is_fail() { general_failures.push(cash_flow_result.convert("App::new()").clone()); }

        // the latest date in the bank's ledger
        let latest_date = bank.get_latest_date();

        // loading the bit bank
        let mut bit_bank = BitBank::default();
        let bit_bank_init_result = bit_bank.init(Vec::new()); // this is not done
        if bit_bank_init_result.is_fail() { initializing_failures.push(bit_bank_init_result.convert("App::new()").clone()); }
        
        
        // creates the app
        let mut app = App {
            app_state: AppState::new(theme, generate_iced_palette(theme), sync, server_address, token, developer_mode),
            save_state: SaveState::new(loaded_successfully),
            settings_state: SettingsState::new(),
            
            bank,
            bank_state: BankState::new(cash_flow_result),
            new_transaction_state: TransactionState::new(None, latest_date),
            edit_transaction_state: TransactionState::new(None, latest_date),
            tag_registry_slip_state_manager: TagRegistrationSlipStateManager::new(tags),
            filter_state: FilterState::new(),
            ring_chart_state: RingChartsState::new(),
            trends_state: TrendsState::new(latest_date),

            bit_bank,
            new_bit_wallet_state: BitWalletState::new(None),
            edit_bit_wallet_state: BitWalletState::new(None),
        };
        
        // checking for loading failures
        for error in initializing_failures { app.get_app_state_mut().pass_error(&error); }
        
        // checking for other failures
        for error in general_failures { app.get_app_state_mut().pass_error(&error); }
        
        // returning the app
        (app, Task::done(Signal::GeneralSignal(GeneralSignal::Launch)))
    }

    
    
    // getters
    /// The tile of the `App`.
    #[must_use]
    pub fn title(&self) -> String { "Ascent".to_string() }
    
    /// Gets the current `Iced` `Theme`.
    #[must_use]
    pub fn iced_theme(&self) -> Theme { self.app_state.iced_theme().clone() }


    
    /// Gets the `AppState` (immutable).
    #[must_use]
    pub fn get_app_state(&self) -> &AppState { &self.app_state }
    
    /// Gets the `AppState` (mutable).
    #[must_use]
    pub fn get_app_state_mut(&mut self) -> &mut AppState { &mut self.app_state }

    /// Gets the `SaveState` (immutable).
    #[must_use]
    pub fn get_save_state(&self) -> &SaveState { &self.save_state }

    /// Gets the `SaveState` (mutable).
    #[must_use]
    pub fn get_save_state_mut(&mut self) -> &mut SaveState { &mut self.save_state }
    
    /// Gets the `SettingsState` (immutable).
    #[must_use]
    pub fn get_settings_state(&self) -> &SettingsState { &self.settings_state }

    /// Gets the `SettingsState` (mutable).
    #[must_use]
    pub fn get_settings_state_mut(&mut self) -> &mut SettingsState { &mut self.settings_state }

    

    /// Gets the `Bank` (immutable).
    #[must_use]
    pub fn get_bank(&self) -> &Bank { &self.bank }

    /// Gets the `BankState` (immutable).
    #[must_use]
    pub fn get_bank_state(&self) -> &BankState { &self.bank_state }

    /// Gets the `BankState` (mutable).
    #[must_use]
    pub fn get_bank_state_mut(&mut self) -> &mut BankState { &mut self.bank_state }

    /// Gets the `TransactionState` for adding a new `Transaction` (immutable).
    #[must_use]
    pub fn get_new_transaction_state(&self) -> &TransactionState { &self.new_transaction_state }

    /// Gets the `TransactionState` for adding a new `Transaction` (mutable).
    #[must_use]
    pub fn get_new_transaction_state_mut(&mut self) -> &mut TransactionState { &mut self.new_transaction_state }
    
    /// Gets the `TransactionState` for editing an existing `Transaction` (immutable).
    #[must_use]
    pub fn get_edit_transaction_state(&self) -> &TransactionState { &self.edit_transaction_state }

    /// Gets the `TransactionState` for editing an existing `Transaction` (mutable).
    #[must_use]
    pub fn get_edit_transaction_state_mut(&mut self) -> &mut TransactionState { &mut self.edit_transaction_state }

    /// Gets the `TagRegistrationSlipStateManager` (immutable).
    #[must_use]
    pub fn get_tag_registry_slip_state_manager(&self) -> &TagRegistrationSlipStateManager { &self.tag_registry_slip_state_manager }

    /// Gets the `TagRegistrationSlipStateManager` (mutable).
    #[must_use]
    pub fn get_tag_registry_slip_state_manager_mut(&mut self) -> &mut TagRegistrationSlipStateManager { &mut self.tag_registry_slip_state_manager }


    
    /// Gets the `FilterState` (immutable).
    #[must_use]
    pub fn get_filter_state(&self) -> &FilterState { &self.filter_state }

    /// Gets the `FilterState` (mutable).
    #[must_use]
    pub fn get_filter_state_mut(&mut self) -> &mut FilterState { &mut self.filter_state }

    /// Gets the `RingChartsState` (immutable).
    #[must_use]
    pub fn get_ring_chart_state(&self) -> &RingChartsState { &self.ring_chart_state }

    /// Gets the `RingChartsState` (mutable).
    #[must_use]
    pub fn get_ring_chart_state_mut(&mut self) -> &mut RingChartsState { &mut self.ring_chart_state }

    /// Gets the `TrendsState` (immutable).
    #[must_use]
    pub fn get_trends_state(&self) -> &TrendsState { &self.trends_state }

    /// Gets the `TrendsState` (mutable).
    #[must_use]
    pub fn get_trends_state_mut(&mut self) -> &mut TrendsState { &mut self.trends_state }


    
    /// Gets the `BitBank` (immutable).
    #[must_use]
    pub fn get_bit_bank(&self) -> &BitBank { &self.bit_bank }

    /// Gets the `BitWalletState` for adding a new `BitWallet` (immutable).
    #[must_use]
    pub fn get_new_bit_wallet_state(&self) -> &BitWalletState { &self.new_bit_wallet_state }
    
    /// Gets the `BitWalletState` for adding a new `BitWallet` (mutable).
    #[must_use]
    pub fn get_new_bit_wallet_state_mut(&mut self) -> &mut BitWalletState { &mut self.new_bit_wallet_state }

    /// Gets the `BitWalletState` for editing a `BitWallet` (immutable).
    #[must_use]
    pub fn get_edit_bit_wallet_state(&self) -> &BitWalletState { &self.edit_bit_wallet_state }

    /// Gets the `BitWalletState` for editing a `BitWallet` (mutable).
    #[must_use]
    pub fn get_edit_bit_wallet_state_mut(&mut self) -> &mut BitWalletState { &mut self.edit_bit_wallet_state }


    
    // running
    /// Processes signals related to keybinds.
    #[allow(clippy::too_many_lines)]
    fn process_keybind_signal(&mut self, signal: KeybindSignal) -> Task<Signal> {
        match signal {
            KeybindSignal::FocusNext => { focus_next() }
            
            KeybindSignal::FocusPrevious => { focus_previous() }
            
            KeybindSignal::AddTransactionKeybind => {
                match self.app_state.page() {
                    Pages::Transactions => { Task::done(Signal::TransactionsPageSignal(TransactionsPageSignal::StartAddingTransaction)) }
                    
                    Pages::AddingTransaction if Transaction::are_raw_parts_valid(
                        &self.new_transaction_state.value_string(),
                        &self.new_transaction_state.currency_string(),
                        &self.new_transaction_state.description_content().text(),
                        &self.new_transaction_state.tags()) => {
                            Task::done(Signal::AddTransactionSignal(AddTransactionSignal::AddTransaction))
                        }

                    Pages::EditingTransaction if Transaction::are_raw_parts_valid(
                        &self.edit_transaction_state.value_string(),
                        &self.edit_transaction_state.currency_string(),
                        &self.edit_transaction_state.description_content().text(),
                        &self.edit_transaction_state.tags()) => {
                            Task::done(Signal::EditTransactionSignal(EditTransactionSignal::EditTransaction))
                        }
                    
                    _ => { Task::none() }
                }
            }
            
            KeybindSignal::AdvanceYearKeybind => {
                match self.app_state.page() {
                    Pages::Transactions => {
                        if let Some(current_year) = self.bank.get_filter(Filters::Primary).get_filter_year() {
                            Task::done(Signal::FilterSignal(FilterSignal::SetFilterYear(Date::get_advanced_year(current_year), Filters::Primary)))
                        }
                        else { Task::done(Signal::FilterSignal(FilterSignal::SetFilterYear(self.bank.get_latest_date_for_filter(Filters::Primary).get_year(), Filters::Primary))) }
                    }
                    
                    Pages::AddingTransaction => {
                        let mut new_date = self.new_transaction_state.date_picker_state().selected_date();
                        new_date.advance_by_year();
                        Task::done(Signal::AddTransactionSignal(AddTransactionSignal::UpdateNewTransactionSelectedDate(Pass(new_date))))
                    }
                    
                    Pages::EditingTransaction => {
                        let mut new_date = self.edit_transaction_state.date_picker_state().selected_date();
                        new_date.advance_by_year();
                        Task::done(Signal::EditTransactionSignal(EditTransactionSignal::UpdateEditTransactionSelectedDate(Pass(new_date))))
                    }
                    
                    _ => { Task::none() }
                }
            }
            
            KeybindSignal::RecedeYearKeybind => {
                match self.app_state.page() {
                    
                    Pages::Transactions => {
                        if let Some(current_year) = self.bank.get_filter(Filters::Primary).get_filter_year() {
                            Task::done(Signal::FilterSignal(FilterSignal::SetFilterYear(Date::get_receded_year(current_year), Filters::Primary)))
                        }
                        else { Task::done(Signal::FilterSignal(FilterSignal::SetFilterYear(self.bank.get_latest_date_for_filter(Filters::Primary).get_year(), Filters::Primary))) }
                    }
                    
                    Pages::AddingTransaction => {
                        let mut new_date = self.new_transaction_state.date_picker_state().selected_date();
                        new_date.recede_by_year();
                        Task::done(Signal::AddTransactionSignal(AddTransactionSignal::UpdateNewTransactionSelectedDate(Pass(new_date))))
                    }
                    
                    Pages::EditingTransaction => {
                        let mut new_date = self.edit_transaction_state.date_picker_state().selected_date();
                        new_date.recede_by_year();
                        Task::done(Signal::EditTransactionSignal(EditTransactionSignal::UpdateEditTransactionSelectedDate(Pass(new_date))))
                    }
                    
                    _ => { Task::none() }
                }
            }
            
            KeybindSignal::AdvanceMonthKeybind => {
                match self.app_state.page() {
                    Pages::Transactions => {
                        if let Some(current_month) = self.bank.get_filter(Filters::Primary).get_filter_month() {
                            Task::done(Signal::FilterSignal(FilterSignal::SetFilterMonth(current_month.get_next(), Filters::Primary)))
                        }
                        else { Task::done(Signal::FilterSignal(FilterSignal::SetFilterMonth(self.bank.get_latest_date_for_filter(Filters::Primary).get_month(), Filters::Primary))) }
                    }
                    
                    Pages::AddingTransaction => {
                        let mut new_date = self.new_transaction_state.date_picker_state().selected_date();
                        new_date.advance_by_month();
                        Task::done(Signal::AddTransactionSignal(AddTransactionSignal::UpdateNewTransactionSelectedDate(Pass(new_date))))
                    }
                    
                    Pages::EditingTransaction => {
                        let mut new_date = self.edit_transaction_state.date_picker_state().selected_date();
                        new_date.advance_by_month();
                        Task::done(Signal::EditTransactionSignal(EditTransactionSignal::UpdateEditTransactionSelectedDate(Pass(new_date))))
                    }
                    
                    _ => { Task::none() }
                }
            }
            
            KeybindSignal::RecedeMonthKeybind => {
                match self.app_state.page() {
                    Pages::Transactions => {
                        if let Some(current_month) = self.bank.get_filter(Filters::Primary).get_filter_month() {
                            Task::done(Signal::FilterSignal(FilterSignal::SetFilterMonth(current_month.get_previous(), Filters::Primary)))
                        }
                        else { Task::done(Signal::FilterSignal(FilterSignal::SetFilterMonth(self.bank.get_latest_date_for_filter(Filters::Primary).get_month(), Filters::Primary))) }
                    }
                    
                    Pages::AddingTransaction => {
                        let mut new_date = self.new_transaction_state.date_picker_state().selected_date();
                        new_date.recede_by_month();
                        Task::done(Signal::AddTransactionSignal(AddTransactionSignal::UpdateNewTransactionSelectedDate(Pass(new_date))))
                    }
                    
                    Pages::EditingTransaction => {
                        let mut new_date = self.edit_transaction_state.date_picker_state().selected_date();
                        new_date.recede_by_month();
                        Task::done(Signal::EditTransactionSignal(EditTransactionSignal::UpdateEditTransactionSelectedDate(Pass(new_date))))
                    }
                    
                    _ => { Task::none() }
                }
            }
            
            KeybindSignal::AdvanceDayKeybind => {
                match self.app_state.page() {
                    Pages::AddingTransaction => {
                        let mut new_date = self.new_transaction_state.date_picker_state().selected_date();
                        new_date.advance_by_day();
                        Task::done(Signal::AddTransactionSignal(AddTransactionSignal::UpdateNewTransactionSelectedDate(Pass(new_date))))
                    }
                    
                    Pages::EditingTransaction => {
                        let mut new_date = self.edit_transaction_state.date_picker_state().selected_date();
                        new_date.advance_by_day();
                        Task::done(Signal::EditTransactionSignal(EditTransactionSignal::UpdateEditTransactionSelectedDate(Pass(new_date))))
                    }
                    
                    _ => { Task::none() }
                }
            }
            
            KeybindSignal::RecedeDayKeybind => {
                match self.app_state.page() {
                    Pages::AddingTransaction => {
                        let mut new_date = self.new_transaction_state.date_picker_state().selected_date();
                        new_date.recede_by_day();
                        Task::done(Signal::AddTransactionSignal(AddTransactionSignal::UpdateNewTransactionSelectedDate(Pass(new_date))))
                    }
                    
                    Pages::EditingTransaction => {
                        let mut new_date = self.edit_transaction_state.date_picker_state().selected_date();
                        new_date.recede_by_day();
                        Task::done(Signal::EditTransactionSignal(EditTransactionSignal::UpdateEditTransactionSelectedDate(Pass(new_date))))
                    }
                    
                    _ => { Task::none() }
                }
            }
        }
    }

    /// Processes signals related to general `App` functions.
    fn process_general_signal(&mut self, signal: GeneralSignal) -> Task<Signal> {
        match signal {
            GeneralSignal::Launch => {
                Task::batch(vec![
                    self.refresh_currency_exchange_task(),
                    self.update_tag_registry_task(),
                    self.update_ring_parse_task(),
                    self.update_trend_parse_task(),
                    self.send_request_task(ClientRequest::Ping),
                    App::flag_finished_interaction_task(),
                ])
            }

            GeneralSignal::ParseServerInteraction(interaction) => {
                client_controller::handle_interaction(self, interaction);

                if let Some(new_request) = self.app_state.get_next_request() { self.send_request_task(new_request) }
                else { Task::none() }
            }

            GeneralSignal::FinishedInteraction => {
                self.app_state.finished_interaction(&self.bank);
                Task::none()
            }
            
            GeneralSignal::FinishedUpdatingCurrencyExchange(updated_currency_exchange, refresh_result) => {
                // this only derives data from previously synched user data, so there is no need for syncing
                if refresh_result.is_fail() {
                    self.app_state.pass_error(&refresh_result);
                    return Task::none()
                }
                
                let action = BankAction::SetRefreshedCurrencyExchange { refreshed_currency_exchange: updated_currency_exchange };
                let result = self.bank.perform(action.clone(), None);
                if result.is_fail() { self.app_state.pass_error(&result); }
                Task::none()
            }
            
            GeneralSignal::FinishedUpdatingTagRegistry(updated_tag_registry) => {
                // this only derives data from previously synched user data, so there is no need for syncing
                let action = BankAction::SetUpdatedTagRegistry { updated_tag_registry };
                let result = self.bank.perform(action.clone(), None);
                if result.is_fail() {
                    self.app_state.pass_error(&result);
                    return Task::none()
                }
                let tags = self.bank.get_tags();
                self.tag_registry_slip_state_manager = TagRegistrationSlipStateManager::new(tags);
                Task::none()
            }
            
            GeneralSignal::InvalidAction(_) => {
                eprintln!("Invalid action!");
                Task::none()
            }
            
            GeneralSignal::DismissCriticalErrors => {
                self.app_state.clear_critical_errors();
                Task::none()
            }
            
            GeneralSignal::DismissMinorErrors => {
                self.app_state.clear_minor_errors();
                self.app_state.update_page(Pages::WarningsPage);
                Task::none()
            }
            
            GeneralSignal::DismissWarnings => {
                self.app_state.clear_minor_errors();
                self.app_state.clear_warnings();
                self.app_state.update_page(Pages::Transactions);
                Task::none()
            }
            
            GeneralSignal::ChangePageTo(page) => {
                self.app_state.update_page(page);
                if page == Pages::Settings { self.refresh_currency_exchange_task() }
                else { Task::none() }
            }

            GeneralSignal::GoHome => {
                self.app_state.update_page(Pages::Transactions);
                Task::none()
            }
            
            GeneralSignal::HelpMe => {
                self.app_state.update_is_helping(true);
                Task::none()
            }
            
            GeneralSignal::DontHelpMe => {
                self.app_state.update_is_helping(false);
                Task::none()
            }
        }
    }

    /// Processes signals related to filtering.
    #[allow(clippy::too_many_lines)]
    fn process_filter_signal(&mut self, signal: FilterSignal) -> Task<Signal> {
        match signal {
            FilterSignal::SetFilterYear(year, filter) => {
                self.bank.set_filter_year(year, filter);
                self.update_cash_flow_result();
                Task::batch(vec![
                    self.update_ring_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
        
            FilterSignal::ClearFilterYear(filter) => {
                self.bank.clear_filter_year(filter);
                self.update_cash_flow_result();
                Task::batch(vec![
                    self.update_ring_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
        
            FilterSignal::SetFilterMonth(month, filter) => {
                self.bank.set_filter_month(month, filter);
                self.update_cash_flow_result();
                Task::batch(vec![
                    self.update_ring_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
        
            FilterSignal::ClearFilterMonth(filter) => {
                self.bank.clear_filter_month(filter);
                self.update_cash_flow_result();
                Task::batch(vec![
                    self.update_ring_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
            
            FilterSignal::AddFilterTag(tag, filter) => {
                self.bank.add_filter_tag(&tag, filter);
                self.update_cash_flow_result();
                Task::batch(vec![
                    self.update_ring_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
    
            FilterSignal::RemoveFilterTag(tag, filter) => {
                self.bank.remove_filter_tag(&tag, filter);
                self.update_cash_flow_result();
                Task::batch(vec![
                    self.update_ring_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
            
            FilterSignal::ClearFilterTags(filter) => {
                self.bank.clear_filter_tags(filter);
                self.update_cash_flow_result();
                Task::batch(vec![
                    self.update_ring_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
        
            FilterSignal::UpdatePrimaryFilterCurrentSearchTermString(term) => {
                self.filter_state.update_primary_filter_current_search_term_string(term);
                Task::none()
            }
            
            FilterSignal::UpdateDeepDive1FilterCurrentSearchTermString(term) => {
                self.filter_state.update_deep_dive_1_filter_current_search_term_string(term);
                Task::none()
            }
            
            FilterSignal::UpdateDeepDive2FilterCurrentSearchTermString(term) => {
                self.filter_state.update_deep_dive_2_filter_current_search_term_string(term);
                Task::none()
            }
        
            FilterSignal::AddFilterSearchTerm(filter) => {
                let term = match filter {
                    Filters::Primary => self.filter_state.primary_filter_current_search_term_string(),
                    Filters::DeepDive1 => self.filter_state.deep_dive_1_filter_current_search_term_string(),
                    Filters::DeepDive2 => self.filter_state.deep_dive_2_filter_current_search_term_string(),
                };
                
                match filter {
                    Filters::Primary => self.filter_state.update_primary_filter_current_search_term_string(String::new()),
                    Filters::DeepDive1 => self.filter_state.update_deep_dive_1_filter_current_search_term_string(String::new()),
                    Filters::DeepDive2 => self.filter_state.update_deep_dive_2_filter_current_search_term_string(String::new()),
                }
                
                self.bank.add_filter_search_term(&term, filter);
                self.update_cash_flow_result();
                Task::batch(vec![
                    self.update_ring_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
            
            FilterSignal::RemoveFilterSearchTerm(term, filter) => {
                self.bank.remove_filter_search_term(&term, filter);
                self.update_cash_flow_result();
                Task::batch(vec![
                    self.update_ring_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
        
            FilterSignal::ClearFilterSearchTerms(filter) => {
                self.bank.clear_filter_search_terms(filter);
                self.update_cash_flow_result();
                Task::batch(vec![
                    self.update_ring_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
            
            FilterSignal::ToggleFilterMode(filter) => {
                self.bank.toggle_filter_mode(filter);
                self.update_cash_flow_result();
                Task::batch(vec![
                    self.update_ring_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
        }
    }

    /// Processes signals related to the transactions page.
    #[allow(clippy::too_many_lines)]
    fn process_transactions_page_signal(&mut self, signal: TransactionsPageSignal) -> Task<Signal> {
        match signal {
            TransactionsPageSignal::StartAddingTransaction => {
                let current_date = self.bank.get_latest_date_for_filter(Filters::Primary);
            
                self.new_transaction_state.update_value_string(String::new());
                self.new_transaction_state.update_currency_string(String::new());
                self.new_transaction_state.date_picker_state_mut().update_mode(DatePickerMode::Hidden);
                self.new_transaction_state.date_picker_state_mut().update_current_year(current_date.get_year());
                self.new_transaction_state.date_picker_state_mut().update_current_month(current_date.get_month());
                self.new_transaction_state.date_picker_state_mut().update_selected_date(current_date);
                self.new_transaction_state.update_description_content(Content::with_text(""));
                self.new_transaction_state.update_current_tag_string(String::new());
                self.new_transaction_state.update_tags(Vec::new());
                self.app_state.update_page(Pages::AddingTransaction);
            
                Task::none()
            }

            TransactionsPageSignal::StartEditingTransaction(id) => {
                let transaction_result = self.bank.get(id);
    
                if let Pass(transaction) = transaction_result {
                    self.edit_transaction_state.update_id(Some(id));
                    self.edit_transaction_state.update_value_string(transaction.value.amount().to_string());
                    self.edit_transaction_state.update_currency_string(transaction.value.currency().to_string());
                    self.edit_transaction_state.date_picker_state_mut().update_mode(DatePickerMode::Hidden);
                    self.edit_transaction_state.date_picker_state_mut().update_current_year(transaction.date.get_year());
                    self.edit_transaction_state.date_picker_state_mut().update_current_month(transaction.date.get_month());
                    self.edit_transaction_state.date_picker_state_mut().update_selected_date(transaction.date);
                    self.edit_transaction_state.update_description_content(Content::with_text(&transaction.description));
                    self.edit_transaction_state.update_current_tag_string(String::new());
                    self.edit_transaction_state.update_tags(transaction.tags.clone());
                    self.edit_transaction_state.update_is_delete_primed(false);
                    self.app_state.update_page(Pages::EditingTransaction);
                }
    
                else { self.app_state.pass_error(&transaction_result.convert::<String>("App::process_transaction_page_signal() - StartEditingTransaction")); }
                
                Task::none()
            }

            TransactionsPageSignal::StartedRenderingRingCharts => {
                self.ring_chart_state.update_is_ready(false);
                Task::none()
            }
            
            TransactionsPageSignal::FinishedRenderingRingCharts(rendered_earning_ring_parse_result, rendered_spending_ring_parse_result) => {
                let (earning_ring_parse_result, earning_ring_parse_render_results) = *rendered_earning_ring_parse_result;
                let (spending_ring_parse_result, spending_ring_parse_render_results) = *rendered_spending_ring_parse_result;
                self.ring_chart_state.update_earning_result(earning_ring_parse_result);
                self.ring_chart_state.update_spending_result(spending_ring_parse_result);
                if earning_ring_parse_render_results.is_fail() { self.app_state.pass_error(&earning_ring_parse_render_results); }
                if spending_ring_parse_render_results.is_fail() { self.app_state.pass_error(&spending_ring_parse_render_results); }
                self.ring_chart_state.update_is_ready(true);
                Task::none()
            }
            
            TransactionsPageSignal::MouseMovedInEarningRingChart(new_pos, layout_size) => {
                // checks if the ring parse is valid
                if self.ring_chart_state.earning_result().is_pass() {
                    // updates hovering
                    let update_hovering_result = self.ring_chart_state.earning_result_mut().wont_fail_ref_mut("This is inside an is_pass() block.", "App::process_transaction_page_signal() - MouseMovedInEarningRingChart").update_hovering(new_pos, layout_size);
                    if update_hovering_result.is_fail() { self.app_state.pass_error(&update_hovering_result); }
                    
                    // updates the hovered segment
                    let hovered_tag = self.ring_chart_state.earning_result().wont_fail_ref("This is inside an is_pass() block.", "App::process_transaction_page_signal() - MouseMovedInEarningRingChart").get_hovered_tag();
                    match hovered_tag {
                        Some(tag) => {
                            let hovered_segment_result = self.ring_chart_state.earning_result().wont_fail_ref("This is inside an is_pass() block.", "App::process_transaction_page_signal() - MouseMovedInEarningRingChart").get_segment(&tag);
                            match hovered_segment_result {
                                Schrod::Pass(segment) => {
                                    self.ring_chart_state.update_hovered_segment(Some(segment.clone()));
                                }
                                Schrod::Fail(_) => {
                                    self.app_state.pass_error(&hovered_segment_result.convert::<String>("App::process_transaction_page_signal() - MouseMovedInEarningRingChart"));
                                    self.ring_chart_state.update_hovered_segment(None);
                                }
                            }
                        }
                        None => { self.ring_chart_state.update_hovered_segment(None); }
                    }
                }
                
                Task::none()
            }
            
            TransactionsPageSignal::MouseMovedInSpendingRingChart(new_pos, layout_size) => {
                // checks if the ring parse is valid
                if self.ring_chart_state.spending_result().is_pass() {
                    // updates hovering
                    let update_hovering_result = self.ring_chart_state.spending_result_mut().wont_fail_ref_mut("This is inside an is_pass() block.", "App::process_transaction_page_signal() - MouseMovedInSpendingRingChart").update_hovering(new_pos, layout_size);
                    if update_hovering_result.is_fail() { self.app_state.pass_error(&update_hovering_result); }
                    
                    // updates the hovered segment
                    let hovered_tag = self.ring_chart_state.spending_result().wont_fail_ref("This is inside an is_pass() block.", "App::process_transaction_page_signal() - MouseMovedInSpendingRingChart").get_hovered_tag();
                    match hovered_tag {
                        Some(tag) => {
                            let hovered_segment_result = self.ring_chart_state.spending_result().wont_fail_ref("This is inside an is_pass() block.", "App::process_transaction_page_signal() - MouseMovedInSpendingRingChart").get_segment(&tag);
                            match hovered_segment_result {
                                Schrod::Pass(segment) => {
                                    self.ring_chart_state.update_hovered_segment(Some(segment.clone()));
                                }
                                Schrod::Fail(_) => {
                                    self.app_state.pass_error(&hovered_segment_result.convert::<String>("App::process_transaction_page_signal() - MouseMovedInSpendingRingChart"));
                                    self.ring_chart_state.update_hovered_segment(None);
                                }
                            }
                        }
                        None => { self.ring_chart_state.update_hovered_segment(None); }
                    }
                }
                
                Task::none()
            }
            
            TransactionsPageSignal::MouseExitedEarningRingChart => {
                // checks if the ring parse is valid
                if self.ring_chart_state.earning_result().is_pass() {
                    // updates hovering
                    let stop_hovering_result = self.ring_chart_state.earning_result_mut().wont_fail_ref_mut("This is inside an is_pass() block.", "App::process_transaction_page_signal() - MouseExitedEarningRingChart").stop_hovering();
                    if stop_hovering_result.is_fail() { self.app_state.pass_error(&stop_hovering_result); }
                    
                    // updates the hovered segment
                    let hovered_tag = self.ring_chart_state.earning_result().wont_fail_ref("This is inside an is_pass() block.", "App::process_transaction_page_signal() - MouseExitedEarningRingChart").get_hovered_tag();
                    match hovered_tag {
                        Some(tag) => {
                            let hovered_segment_result = self.ring_chart_state.earning_result().wont_fail_ref("This is inside an is_pass() block.", "App::process_transaction_page_signal() - MouseExitedEarningRingChart").get_segment(&tag);
                            match hovered_segment_result {
                                Schrod::Pass(segment) => {
                                    self.ring_chart_state.update_hovered_segment(Some(segment.clone()));
                                }
                                Schrod::Fail(_) => {
                                    self.app_state.pass_error(&hovered_segment_result.convert::<String>("App::process_transaction_page_signal() - MouseExitedEarningRingChart"));
                                    self.ring_chart_state.update_hovered_segment(None);
                                }
                            }
                        }
                        None => { self.ring_chart_state.update_hovered_segment(None); }
                    }
                }
                
                Task::none()
            }
            
            TransactionsPageSignal::MouseExitedSpendingRingChart => {
                // checks if the ring parse is valid
                if self.ring_chart_state.spending_result().is_pass() {
                    // updates hovering
                    let stop_hovering_result = self.ring_chart_state.spending_result_mut().wont_fail_ref_mut("This is inside an is_pass() block.", "App::process_transaction_page_signal() - MouseExitedSpendingRingChart").stop_hovering();
                    if stop_hovering_result.is_fail() { self.app_state.pass_error(&stop_hovering_result); }
                    
                    // updates the hovered segment
                    let hovered_tag = self.ring_chart_state.spending_result().wont_fail_ref("This is inside an is_pass() block.", "App::process_transaction_page_signal() - MouseExitedSpendingRingChart").get_hovered_tag();
                    match hovered_tag {
                        Some(tag) => {
                            let hovered_segment_result = self.ring_chart_state.spending_result().wont_fail_ref("This is inside an is_pass() block.", "App::process_transaction_page_signal() - MouseExitedSpendingRingChart").get_segment(&tag);
                            match hovered_segment_result {
                                Schrod::Pass(segment) => {
                                    self.ring_chart_state.update_hovered_segment(Some(segment.clone()));
                                }
                                Schrod::Fail(_) => {
                                    self.app_state.pass_error(&hovered_segment_result.convert::<String>("App::process_transaction_page_signal() - MouseExitedSpendingRingChart"));
                                    self.ring_chart_state.update_hovered_segment(None);
                                }
                            }
                        }
                        None => { self.ring_chart_state.update_hovered_segment(None); }
                    }
                }
                
                Task::none()
            }
            
            TransactionsPageSignal::OpenTagRegistry => {
                self.app_state.update_page(Pages::TagRegistry);
                Task::none()
            }
        }
    }

    /// Processes signals related to adding a new `Transaction`.
    fn process_add_transaction_signal(&mut self, signal: AddTransactionSignal) -> Task<Signal> {
        match signal {
            AddTransactionSignal::AddTransaction => {
                let action = BankAction::AddTransactionFromRawParts {
                    value_string: self.new_transaction_state.value_string(),
                    currency_string: self.new_transaction_state.currency_string(),
                    date: self.new_transaction_state.date_picker_state().selected_date(),
                    description: self.new_transaction_state.description_content().text(),
                    tags: self.new_transaction_state.tags(),
                };
                let result = self.bank.perform(action.clone(), None);
            
                match result {
                    Pass(()) => {
                        let starting_client_revision = self.bank.get_previous_revision();
                        let resulting_client_revision = self.bank.get_last_revision();
                        
                        self.app_state.update_page(Pages::Transactions);
                        self.update_cash_flow_result();
                        Task::batch(vec![
                            self.refresh_currency_exchange_task(),
                            self.update_tag_registry_task(),
                            self.save_bank_data_task(),
                            self.update_ring_parse_task(),
                            self.update_trend_parse_task(),
                            App::flag_finished_interaction_task(),
                            self.send_request_task(ClientRequest::Perform { action, starting_client_revision, resulting_client_revision }),
                        ])
                    }
                    Fail(_) => {
                        self.app_state.pass_error(&result);
                        App::flag_finished_interaction_task()
                    }
                }
            }
        
            AddTransactionSignal::UpdateNewTransactionValueString(new_value_string) => {
                self.new_transaction_state.update_value_string(new_value_string);
                Task::none()
            }
    
            AddTransactionSignal::UpdateNewTransactionCurrencyString(new_currency_string) => {
                self.new_transaction_state.update_currency_string(new_currency_string);
                Task::none()
            }
    
            AddTransactionSignal::UpdateNewTransactionDatePickerMode(new_mode) => {
                self.new_transaction_state.date_picker_state_mut().update_mode(new_mode);
                Task::none()
            }
    
            AddTransactionSignal::AdvanceNewTransactionCurrentYear => {
                // do to technical reasons in how dates can be used, a date year must be four digits long
                if self.new_transaction_state.date_picker_state().current_year() >= 9999 { return Task::none(); }
                let new_year = self.new_transaction_state.date_picker_state().current_year() + 1;
                self.new_transaction_state.date_picker_state_mut().update_current_year(new_year);
                Task::none()
            }
    
            AddTransactionSignal::RecedeNewTransactionCurrentYear => {
                // do to technical reasons in how dates can be used, a date year must be four digits long
                if self.new_transaction_state.date_picker_state().current_year() <= 1000 { return Task::none(); }
                let new_year = self.new_transaction_state.date_picker_state().current_year() - 1;
                self.new_transaction_state.date_picker_state_mut().update_current_year(new_year);
                Task::none()
            }
    
            AddTransactionSignal::UpdateNewTransactionCurrentMonth(new_month) => {
                self.new_transaction_state.date_picker_state_mut().update_current_month(new_month);
                self.new_transaction_state.date_picker_state_mut().update_mode(DatePickerMode::ShowingDaysInMonth);
                Task::none()
            }
            
            AddTransactionSignal::UpdateNewTransactionSelectedDate(new_date_result) => {
                match new_date_result {
                    Pass(new_date) => {
                        self.new_transaction_state.date_picker_state_mut().update_selected_date(new_date);
                        self.new_transaction_state.date_picker_state_mut().update_mode(DatePickerMode::Hidden);
                    }
                    Fail(_) => { self.app_state.pass_error(&new_date_result); }
                }
                
                Task::none()
            }
            
            AddTransactionSignal::UpdateNewTransactionDescriptionContent(action) => {
                self.new_transaction_state.description_content_mut().perform(action);
                Task::none()
            }
    
            AddTransactionSignal::UpdateNewTransactionCurrentTagString(new_tag_string) => {
                self.new_transaction_state.update_current_tag_string(new_tag_string);
                Task::none()
            }
    
            AddTransactionSignal::AddNewTransactionTag(tag_string) => {
                let new_tag_result = Tag::new(&tag_string);
                
                match new_tag_result {
                    Pass(new_tag) => {
                        self.new_transaction_state.add_tag(new_tag);
                        self.new_transaction_state.update_current_tag_string(String::new());
                    }
                    Fail(_) => { self.app_state.pass_error(&new_tag_result); }
                }
                
                Task::none()
            }
    
            AddTransactionSignal::RemoveNewTransactionTag(tag) => {
                let mut tags = self.new_transaction_state.tags();
                tags.retain(|t| *t != tag);
                self.new_transaction_state.update_tags(tags);
                Task::none()
            }
        }
    }

    /// Processes signals related to editing an existing `Transaction`.
    #[allow(clippy::too_many_lines)]
    fn process_edit_transaction_signal(&mut self, signal: EditTransactionSignal) -> Task<Signal> {
        match signal {
            EditTransactionSignal::EditTransaction => {
                // ensures that the id was set
                let id_result = Schrod::from_option(self.edit_transaction_state.id(), "Transaction id was not set!", "App::process_edit_transaction_signal() - EditTransaction");
                // fails if it is not
                if id_result.is_fail() {
                    self.app_state.pass_error(&id_result);
                    App::flag_finished_interaction_task()
                }
                // continues if it is
                else {
                    let id = id_result.wont_fail("This is past an is_fail() guard clause.", "App::process_edit_transaction_signal() - EditTransaction");
                    let action = BankAction::EditTransactionFromRawParts {
                        transaction_id: id,
                        value_string: self.edit_transaction_state.value_string(),
                        currency_string: self.edit_transaction_state.currency_string(),
                        date: self.edit_transaction_state.date_picker_state().selected_date(),
                        description: self.edit_transaction_state.description_content().text(),
                        tags: self.edit_transaction_state.tags(),
                    };
                    let result = self.bank.perform(action.clone(), None);

                    // returns the result
                    match result {
                        Pass(()) => {
                            let starting_client_revision = self.bank.get_previous_revision();
                            let resulting_client_revision = self.bank.get_last_revision();
                            
                            self.app_state.update_page(Pages::Transactions);
                            self.update_cash_flow_result();
                            Task::batch(vec![
                                self.refresh_currency_exchange_task(),
                                self.update_tag_registry_task(),
                                self.save_bank_data_task(),
                                self.update_ring_parse_task(),
                                self.update_trend_parse_task(),
                                App::flag_finished_interaction_task(),
                                self.send_request_task(ClientRequest::Perform { action, starting_client_revision, resulting_client_revision }),
                            ])
                        }
                        Fail(_) => {
                            self.app_state.pass_error(&result);
                            App::flag_finished_interaction_task()
                        }
                    }
                }
            }

            EditTransactionSignal::PrimeRemoveTransaction => {
                self.edit_transaction_state.update_is_delete_primed(true);
                Task::none()
            }

            EditTransactionSignal::UnprimeRemoveTransaction => {
                self.edit_transaction_state.update_is_delete_primed(false);
                Task::none()
            }

            EditTransactionSignal::RemoveTransaction => {
                // ensures that the id was set
                let id_result = Schrod::from_option(self.edit_transaction_state.id(), "Transaction id was not set!", "App::process_edit_transaction_signal() - RemoveTransaction");
                // fails if it is not
                if id_result.is_fail() {
                    self.edit_transaction_state.update_is_delete_primed(false);
                    self.app_state.pass_error(&id_result);
                    App::flag_finished_interaction_task()
                }
                // continues if it is
                else {
                    let id = id_result.wont_fail("This is past an is_fail() guard clause.", "App::process_edit_transaction_signal() - RemoveTransaction");
                    let action = BankAction::RemoveTransaction { transaction_id: id };
                    let result = self.bank.perform(action.clone(), None);
                    
                    match result {
                        Pass(()) => {
                            let starting_client_revision = self.bank.get_previous_revision();
                            let resulting_client_revision = self.bank.get_last_revision();
                            
                            self.edit_transaction_state.update_is_delete_primed(false);
                            self.app_state.update_page(Pages::Transactions);
                            self.update_cash_flow_result();
                            Task::batch(vec![
                                self.refresh_currency_exchange_task(),
                                self.update_tag_registry_task(),
                                self.save_bank_data_task(),
                                self.update_ring_parse_task(),
                                self.update_trend_parse_task(),
                                App::flag_finished_interaction_task(),
                                self.send_request_task(ClientRequest::Perform { action, starting_client_revision, resulting_client_revision }),
                            ])
                        }
                        Fail(_) => {
                            self.app_state.pass_error(&result);
                            App::flag_finished_interaction_task()
                        }
                    }
                }
            }
            
            EditTransactionSignal::UpdateEditTransactionValueString(new_value_string) => {
                self.edit_transaction_state.update_value_string(new_value_string);
                Task::none()
            }

            EditTransactionSignal::UpdateEditTransactionCurrencyString(new_currency_string) => {
                self.edit_transaction_state.update_currency_string(new_currency_string);
                Task::none()
            }

            EditTransactionSignal::UpdateEditTransactionDatePickerMode(new_mode) => {
                self.edit_transaction_state.date_picker_state_mut().update_mode(new_mode);
                Task::none()
            }

            EditTransactionSignal::AdvanceEditTransactionCurrentYear => {
                // do to technical reasons in how dates can be used, a date year must be four digits long
                if self.edit_transaction_state.date_picker_state().current_year() >= 9999 { return Task::none(); }
                let new_year = self.edit_transaction_state.date_picker_state().current_year() + 1;
                self.edit_transaction_state.date_picker_state_mut().update_current_year(new_year);
                Task::none()
            }

            EditTransactionSignal::RecedeEditTransactionCurrentYear => {
                // do to technical reasons in how dates can be used, a date year must be four digits long
                if self.edit_transaction_state.date_picker_state().current_year() <= 1000 { return Task::none() }
                let new_year = self.edit_transaction_state.date_picker_state().current_year() - 1;
                self.edit_transaction_state.date_picker_state_mut().update_current_year(new_year);
                Task::none()
            }

            EditTransactionSignal::UpdateEditTransactionCurrentMonth(new_month) => {
                self.edit_transaction_state.date_picker_state_mut().update_current_month(new_month);
                self.edit_transaction_state.date_picker_state_mut().update_mode(DatePickerMode::ShowingDaysInMonth);
                Task::none()
            }
            
            EditTransactionSignal::UpdateEditTransactionSelectedDate(edit_date_result) => {
                match edit_date_result {
                    Pass(new_date) => {
                        self.edit_transaction_state.date_picker_state_mut().update_selected_date(new_date);
                        self.edit_transaction_state.date_picker_state_mut().update_mode(DatePickerMode::Hidden);
                    }
                    Fail(_) => { self.app_state.pass_error(&edit_date_result); }
                }
                
                Task::none()
            }
            
            EditTransactionSignal::UpdateEditTransactionDescriptionContent(action) => {
                self.edit_transaction_state.description_content_mut().perform(action);
                Task::none()
            }

            EditTransactionSignal::UpdateEditTransactionCurrentTagString(new_tag_string) => {
                self.edit_transaction_state.update_current_tag_string(new_tag_string);
                Task::none()
            }

            EditTransactionSignal::AddEditTransactionTag(tag_string) => {
                let new_tag_result = Tag::new(&tag_string);
                
                match new_tag_result {
                    Pass(new_tag) => {
                        self.edit_transaction_state.add_tag(new_tag);
                        self.edit_transaction_state.update_current_tag_string(String::new());
                    }
                    Fail(_) => { self.app_state.pass_error(&new_tag_result); }
                }
                
                Task::none()
            }
            
            EditTransactionSignal::RemoveEditTransactionTag(tag) => {
                let mut tags = self.edit_transaction_state.tags();
                tags.retain(|t| *t != tag);
                self.edit_transaction_state.update_tags(tags);
                Task::none()
            }
        }
    }

    /// Processes signals related to the `TagRegistry`.
    fn process_tag_registry_signal(&mut self, signal: TagRegistrySignal) -> Task<Signal> {
        match signal {
            TagRegistrySignal::ExpandTag(tag) => {
                self.tag_registry_slip_state_manager.expand(&tag);
                Task::none()
            }
            
            TagRegistrySignal::CollapseTag(tag) => { // todo remove if unused
                self.tag_registry_slip_state_manager.collapse(&tag);
                Task::none()
            }
            
            TagRegistrySignal::SetTagColor(tag, color) => {
                let action = BankAction::SetTagRegistration { reference_tag: tag.clone(), color };
                let result = self.bank.perform(action.clone(), None);

                match result {
                    Pass(()) => {
                        let starting_client_revision = self.bank.get_previous_revision();
                        let resulting_client_revision = self.bank.get_last_revision();
                        
                        self.tag_registry_slip_state_manager.collapse(&tag);
                        Task::batch(vec![
                            self.save_bank_data_task(),
                            self.update_ring_parse_task(),
                            self.update_trend_parse_task(),
                            App::flag_finished_interaction_task(),
                            self.send_request_task(ClientRequest::Perform { action, starting_client_revision, resulting_client_revision }),
                        ])
                    },
                    Fail(_) => {
                        self.app_state.pass_error(&result);
                        App::flag_finished_interaction_task()
                    }
                }
            }

            TagRegistrySignal::ResetTag(tag) => {
                let action = BankAction::RemoveTagRegistration { reference_tag: tag.clone() };
                let result = self.bank.perform(action.clone(), None);
                
                match result {
                    Pass(()) => {
                        let starting_client_revision = self.bank.get_previous_revision();
                        let resulting_client_revision = self.bank.get_last_revision();
                        
                        self.tag_registry_slip_state_manager.collapse(&tag);
                        Task::batch(vec![
                            self.save_bank_data_task(),
                            self.update_ring_parse_task(),
                            self.update_trend_parse_task(),
                            App::flag_finished_interaction_task(),
                            self.send_request_task(ClientRequest::Perform { action, starting_client_revision, resulting_client_revision }),
                        ])
                    },
                    Fail(_) => {
                        self.app_state.pass_error(&result);
                        App::flag_finished_interaction_task()
                    }
                }
            }
        }
    }

    /// Processes signals related to the trends page.
    fn process_trends_signal(&mut self, signal: TrendsSignal) -> Task<Signal> {
        match signal {
            TrendsSignal::SetTrendingInterval(interval) => {
                self.trends_state.update_interval(interval);
                Task::batch(vec![
                    self.update_trend_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
            
            TrendsSignal::ToggleShowBalance => {
                self.trends_state.toggle_show_balance_line();
                Task::batch(vec![
                    self.update_trend_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
        
            TrendsSignal::AddTrendingTag(tag) => {
                self.trends_state.add_tag(tag);
                Task::batch(vec![
                    self.update_trend_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
        
            TrendsSignal::RemoveTrendingTag(tag) => {
                let mut tags = self.trends_state.tags();
                tags.retain(|t| *t != tag);
                self.trends_state.update_tags(tags);
                Task::batch(vec![
                    self.update_trend_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
        
            TrendsSignal::ExtendTrendingLength => {
                if self.trends_state.length() < 12 { self.trends_state.update_length(self.trends_state.length() + 1); }
                Task::batch(vec![
                    self.update_trend_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
        
            TrendsSignal::ReduceTrendingLength => {
                if self.trends_state.length() > 1 { self.trends_state.update_length(self.trends_state.length() - 1); }
                Task::batch(vec![
                    self.update_trend_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
            
            TrendsSignal::StartedRenderingTrendParse => {
                self.trends_state.update_is_ready(false);
                Task::none()
            }
        
            TrendsSignal::FinishedRenderingTrendParse(new_trend_parse, render_results) => {
                self.trends_state.update_trend_parse_result(Pass(new_trend_parse));
                if render_results.is_fail() { self.app_state.pass_error(&render_results); }
                self.trends_state.update_is_ready(true);
                Task::none()
            }
        
            TrendsSignal::FailedToRenderTrendParse => {
                self.trends_state.update_is_ready(true);
                Task::none()
            }
        }
    }

    /*
    /// Processes signals related to the bit wallets page.
    fn process_bit_wallets_page_signal(&mut self, signal: BitWalletsPageSignal) -> Task<Signal> {
        match signal {
            BitWalletsPageSignal::StartAddingBitWallet => {
                self.new_bit_wallet_state.update_name_string(String::new());
                self.new_bit_wallet_state.update_coin_string(String::new());
                self.app_state.update_page(Pages::AddingBitWallet);
            
                Task::none()
            }
            
            BitWalletsPageSignal::StartEditingBitWallet(id) => {
                let wallet_result = self.bit_bank.get_wallet(id);
    
                if let Pass(wallet) = wallet_result {
                    self.edit_bit_wallet_state.update_id(Some(id));
                    self.edit_bit_wallet_state.update_name_string(wallet.get_name());
                    self.edit_bit_wallet_state.update_coin_string(wallet.get_coin_string());
                    self.edit_bit_wallet_state.update_is_delete_primed(false);
                    self.app_state.update_page(Pages::EditingBitWallet);
                }
    
                else { self.app_state.pass_error(&wallet_result.convert::<String>("App::process_bit_wallets_page_signal() - StartEditingBitWallet")); }
                
                Task::none()
            }
            
            #[allow(unused_variables)]
            BitWalletsPageSignal::OpenBitWallet(id) => {
                Task::none()
            }
        }
    }

    /// Processes signals related to adding a new `BitWallet`.
    fn process_add_bit_wallet_signal(&mut self, signal: AddBitWalletSignal) -> Task<Signal> {
        match signal {
            AddBitWalletSignal::AddBitWallet => {
                let result = self.bit_bank.add_wallet(
                    self.new_bit_wallet_state.name_string(),
                    self.new_bit_wallet_state.coin_string(),
                );
            
                match result {
                    Pass(()) => {
                        self.app_state.update_page(Pages::BitWallets);
                        Task::batch(vec![
                            self.save_bank_data_task(),
                            App::flag_finished_interaction_task(),
                        ])
                    }
                    Fail(_) => {
                        self.app_state.pass_error(&result);
                        App::flag_finished_interaction_task()
                    }
                }
            }
        
            AddBitWalletSignal::UpdateNewBitWalletNameString(new_name_string) => {
                self.new_bit_wallet_state.update_name_string(new_name_string);
                Task::none()
            }
    
            AddBitWalletSignal::UpdateNewBitWalletCoinString(new_coin_string) => {
                self.new_bit_wallet_state.update_coin_string(new_coin_string);
                Task::none()
            }
        }
    }

    /// Processes signals related to editing an existing `BitWallet`.
    fn process_edit_bit_wallet_signal(&mut self, signal: EditBitWalletSignal) -> Task<Signal> {
        match signal {
            EditBitWalletSignal::EditBitWallet => {
                // ensures that the id was set
                let id_result = Schrod::from_option(self.edit_bit_wallet_state.id(), "Bit Wallet id was not set!", "App::process_edit_bit_wallet_signal() - EditBitWallet");
                // fails if it is not
                if id_result.is_fail() {
                    self.app_state.pass_error(&id_result);
                    App::flag_finished_interaction_task()
                }
                // continues if it is
                else {
                    let id = id_result.wont_fail("This is past an is_fail() guard clause.", "App::process_edit_bit_wallet_signal() - EditBitWallet");
                    
                    // checks if the wallet can be found
                    let can_find_wallet = self.bit_bank.get_wallet(id).is_pass();
                    if !can_find_wallet {
                        self.app_state.pass_error(&self.bit_bank.get_wallet(id));
                        return App::flag_finished_interaction_task()
                    }

                    // edits
                    let edit_name_result = self.bit_bank.edit_name(id, self.edit_bit_wallet_state.name_string());
                    let edit_coin_result = self.bit_bank.edit_name(id, self.edit_bit_wallet_state.coin_string());

                    // if it fails
                    if edit_name_result.is_fail() || edit_coin_result.is_fail() {
                        let result = Schrod::collect_and_fail(&[edit_name_result, edit_coin_result], "App::process_edit_bit_wallet_signal() - EditBitWallet");
                        self.app_state.pass_error(&result);
                        App::flag_finished_interaction_task()
                    }

                    // if it succeeds
                    else {
                        self.app_state.update_page(Pages::BitWallets);
                        Task::batch(vec![
                            self.save_bank_data_task(),
                            App::flag_finished_interaction_task(),
                        ])
                    }
                }
            }

            EditBitWalletSignal::PrimeRemoveBitWallet => {
                self.edit_bit_wallet_state.update_is_delete_primed(true);
                Task::none()
            }

            EditBitWalletSignal::UnprimeRemoveBitWallet => {
                self.edit_bit_wallet_state.update_is_delete_primed(false);
                Task::none()
            }

            EditBitWalletSignal::RemoveBitWallet => {
                // ensures that the id was set
                let id_result = Schrod::from_option(self.edit_bit_wallet_state.id(), "Bit Wallet id was not set!", "App::process_edit_bit_wallet_signal() - RemoveBitWallet");
                // fails if it is not
                if id_result.is_fail() {
                    self.edit_bit_wallet_state.update_is_delete_primed(false);
                    self.app_state.pass_error(&id_result);
                    App::flag_finished_interaction_task()
                }
                // continues if it is
                else {
                    let id = id_result.wont_fail("This is past an is_fail() guard clause.", "App::process_edit_bit_wallet_signal() - RemoveBitWallet");
                    self.bit_bank.remove_wallet(id);
                    
                    self.edit_bit_wallet_state.update_is_delete_primed(false);
                    self.app_state.update_page(Pages::BitWallets);
                    Task::batch(vec![
                        self.save_bank_data_task(),
                        App::flag_finished_interaction_task(),
                    ])
                }
            }
            
            EditBitWalletSignal::UpdateEditBitWalletNameString(new_name_string) => {
                self.edit_bit_wallet_state.update_name_string(new_name_string);
                Task::none()
            }

            EditBitWalletSignal::UpdateEditBitWalletCoinString(new_coin_string) => {
                self.edit_bit_wallet_state.update_coin_string(new_coin_string);
                Task::none()
            }
        }
    }
    */
    
    /// Processes signals related to settings.
    #[allow(clippy::too_many_lines)]
    fn process_settings_signal(&mut self, signal: SettingsSignal) -> Task<Signal> {
        match signal {
            SettingsSignal::ChangeTheme(theme) => {
                self.update_material_theme(theme);
                Task::batch(vec![
                    self.save_preferences_task(),
                    self.update_ring_parse_task(),
                    self.update_trend_parse_task(),
                    App::flag_finished_interaction_task(),
                ])
            }
            
            SettingsSignal::ToggleDeveloperMode => {
                self.app_state.toggle_developer_mode();
                Task::batch(vec![
                    self.save_preferences_task(),
                    App::flag_finished_interaction_task(),
                ])
            }

            SettingsSignal::UpdateNewMainCurrencyString(currency_string) => {
                self.settings_state.update_new_main_currency_string(currency_string);
                Task::none()
            }

            SettingsSignal::SetMainCurrency => {
                if Transaction::can_parse_to_currency(&self.settings_state.new_main_currency_string()) {
                    let action = BankAction::SetMainCurrency { new_main_currency_string: self.settings_state.new_main_currency_string() };
                    let set_result = self.bank.perform(action.clone(), None);

                    match set_result {
                        Pass(()) => {
                            let starting_client_revision = self.bank.get_previous_revision();
                            let resulting_client_revision = self.bank.get_last_revision();
                            
                            self.settings_state.update_new_main_currency_string(String::new());
                            self.update_cash_flow_result();
                            Task::batch(vec![
                                self.refresh_currency_exchange_task(),
                                self.save_bank_data_task(),
                                self.update_ring_parse_task(),
                                self.update_trend_parse_task(),
                                App::flag_finished_interaction_task(),
                                self.send_request_task(ClientRequest::Perform { action, starting_client_revision, resulting_client_revision }),
                            ])
                        },
                        Fail(_) => {
                            self.app_state.pass_error(&set_result);
                            App::flag_finished_interaction_task()
                        }
                    }
                    
                }

                else { App::flag_finished_interaction_task() }
            }

            SettingsSignal::UpdateNewTimePriceString(time_price_string) => {
                self.settings_state.update_new_time_price_string(time_price_string);
                Task::none()
            }
            
            SettingsSignal::SetTimePrice => {
                if CurrencyExchange::is_time_price_string_valid(&self.settings_state.new_time_price_string()) {
                    let action = BankAction::SetTimePrice { new_time_price_string: self.settings_state.new_time_price_string() };
                    let set_result = self.bank.perform(action.clone(), None);

                    match set_result {
                        Pass(()) => {
                            let starting_client_revision = self.bank.get_previous_revision();
                            let resulting_client_revision = self.bank.get_last_revision();
                            
                            self.settings_state.update_new_time_price_string(String::new());
                            self.update_cash_flow_result();
                            Task::batch(vec![
                                self.refresh_currency_exchange_task(),
                                self.save_bank_data_task(),
                                self.update_ring_parse_task(),
                                self.update_trend_parse_task(),
                                App::flag_finished_interaction_task(),
                                self.send_request_task(ClientRequest::Perform { action, starting_client_revision, resulting_client_revision }),
                            ])
                        },
                        Fail(_) => {
                            self.app_state.pass_error(&set_result);
                            App::flag_finished_interaction_task()
                        }
                    }
                }

                else { App::flag_finished_interaction_task() }
            }

            SettingsSignal::SetFlowType(flow_type) => {
                let action = BankAction::SetFlowType { new_flow_type: flow_type };
                let set_result = self.bank.perform(action.clone(), None);
                
                match set_result {
                    Pass(()) => {
                        let starting_client_revision = self.bank.get_previous_revision();
                        let resulting_client_revision = self.bank.get_last_revision();
                        
                        self.update_cash_flow_result();
                        Task::batch(vec![
                            self.refresh_currency_exchange_task(),
                            self.save_bank_data_task(),
                            self.update_ring_parse_task(),
                            self.update_trend_parse_task(),
                            App::flag_finished_interaction_task(),
                            self.send_request_task(ClientRequest::Perform { action, starting_client_revision, resulting_client_revision }),
                        ])
                    },
                    Fail(_) => {
                        self.app_state.pass_error(&set_result);
                        App::flag_finished_interaction_task()
                    }
                }
            }

            SettingsSignal::UpdateNewExchangeRateString(from_string, to_string, new_rate_string) => {
                let rate_result = self.bank.currency_exchange.get_mut(&from_string, &to_string);
                if rate_result.is_none() {
                    self.app_state.pass_error(&Schrod::<()>::new_fail("Failed to get ExchangeRate to update new_rate_string!", "App::process_settings_signal() - UpdateNewExchangeRateString"));
                    return Task::none();
                }
                let rate = Schrod::from_option(rate_result, "Failed to get ExchangeRate!", "App::process_settings_signal() - UpdateNewExchangeRateString").wont_fail("This is past an option guard clause.", "App::process_settings_signal() - UpdateNewExchangeRateString");
                rate.new_rate_string = new_rate_string;
                Task::none()
            }

            SettingsSignal::TrySetNewExchangeRate(from_string, to_string, new_rate_string) => {
                let f64_result = Schrod::from_result(new_rate_string.parse::<f64>(), "Failed to convert new_rate_string to f64!", "App::process_settings_signal() - TrySetNewExchangeRate");
                if f64_result.is_fail() { return Task::none(); }
                let decimal_result = Schrod::from_option(Decimal::from_f64(f64_result.wont_fail("This is past an is_fail() guard clause.", "App::process_settings_signal() - TrySetNewExchangeRateString")), "Failed to convert f64 to Decimal!", "App::process_settings_signal() - TrySetNewExchangeRateString");
                if decimal_result.is_fail() { return Task::none(); }
                let rate = decimal_result.wont_fail("This is past an option guard clause.", "App::process_settings_signal() - TrySetNewExchangeRate");
                if rate <= Decimal::from(0) { return Task::none(); }

                let action = BankAction::SetExchangeRate { from: from_string, to: to_string, rate };
                let set_result = self.bank.perform(action.clone(), None);

                match set_result {
                    Pass(()) => {
                        let starting_client_revision = self.bank.get_previous_revision();
                        let resulting_client_revision = self.bank.get_last_revision();
                        
                        self.update_cash_flow_result();
                        Task::batch(vec![
                            self.save_bank_data_task(),
                            self.update_ring_parse_task(),
                            self.update_trend_parse_task(),
                            App::flag_finished_interaction_task(),
                            self.send_request_task(ClientRequest::Perform { action, starting_client_revision, resulting_client_revision }),
                        ])
                    },
                    Fail(_) => {
                        self.app_state.pass_error(&set_result);
                        App::flag_finished_interaction_task()
                    }
                }
            }

            SettingsSignal::ToggleSync => {
                self.app_state.toggle_sync();
                let new_state = if self.app_state.sync() { ConnectionState::Good } else { ConnectionState::None };
                self.app_state.update_connection_state(new_state);
                
                Task::batch(vec![
                    self.save_preferences_task(),
                    App::send_request_task(self, ClientRequest::Ping),
                    App::flag_finished_interaction_task(),
                ])
            }

            SettingsSignal::UpdateSyncServerAddress(new_address) => {
                self.app_state.update_server_address(new_address);
                Task::batch(vec![
                    self.save_preferences_task(),
                    App::send_request_task(self, ClientRequest::Ping),
                    App::flag_finished_interaction_task(),
                ])
            }

            SettingsSignal::UpdateNewTokenString(new_token_string) => {
                self.app_state.update_new_token_string(new_token_string);
                Task::none()
            }

            SettingsSignal::UpdateToken => {
                let token = self.app_state.new_token_string();
                self.app_state.update_new_token_string(String::new());
                self.app_state.update_token(token);
                Task::batch(vec![
                    self.save_auth_data(),
                    App::send_request_task(self, ClientRequest::Ping),
                    App::flag_finished_interaction_task(),
                ])
            }
        }
    }

    /// Processes signals related to saving and loading.
    #[allow(clippy::too_many_lines)]
    fn process_save_data_signal(&mut self, signal: SaveDataSignal) -> Task<Signal> {
        match signal {
            SaveDataSignal::FinishedSavingAppData(app_data_save_result) => {
                let mut saved_successfully = true;
                
                if let Fail(_) = app_data_save_result { saved_successfully = false; self.app_state.pass_error(&app_data_save_result); }
                
                self.save_state.update_saved_successfully(saved_successfully);
                Task::none()
            }
            
            SaveDataSignal::FinishedSavingBankData(bank_data_save_result) => {
                let mut saved_successfully = true;
                
                if let Fail(_) = bank_data_save_result { saved_successfully = false; self.app_state.pass_error(&bank_data_save_result); }
                
                self.save_state.update_saved_successfully(saved_successfully);
                Task::none()
            }

            // todo: I do not think this is ever called
            SaveDataSignal::FinishedSavingSyncData(sync_data_save_result) => {
                let mut saved_successfully = true;
                
                if let Fail(_) = sync_data_save_result { saved_successfully = false; self.app_state.pass_error(&sync_data_save_result); }
                
                self.save_state.update_saved_successfully(saved_successfully);
                Task::none()
            }
            
            SaveDataSignal::OpenImportFilePicker => {
                Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .set_title("Import File")
                            .add_filter("JSON", &["json"])
                            .add_filter("All Files", &["*"])
                            .pick_file()
                            .await
                            .map(|f| f.path().to_path_buf())
                    },
                    |result| match result {
                        Some(path) => Signal::SaveDataSignal(SaveDataSignal::ImportFileSelected(path)),
                        None => Signal::GeneralSignal(GeneralSignal::InvalidAction("No file selected".to_string())),
                    },
                )
            }
            
            SaveDataSignal::ImportFileSelected(path) => {
                let import_data_result = SaveData::load_from(&path);
                if let Pass(import_data) = import_data_result {
                    self.save_state.update_import_data(Some(import_data));
                    self.app_state.update_page(Pages::ConfirmImport);
                    Task::none()
                }
                else {
                    self.app_state.pass_error(&import_data_result);
                    self.save_state.update_import_data(None);
                    Task::none()
                }
            }
            
            SaveDataSignal::ConfirmImport => {
                if let Some(import_data) = self.save_state.import_data() {
                    #[allow(clippy::collapsible_match)]
                    match import_data {
                        SaveData::BankData { history, transactions, currency_exchange, tag_registry } => {
                            let mut new_bank = Bank::default();
                            new_bank.init(history.clone(), transactions.clone(), currency_exchange.clone(), tag_registry.clone());
                            
                            self.bank = new_bank;
                            self.save_state.update_import_data(None);
                            self.app_state.update_page(Pages::Transactions);
                            
                            self.update_cash_flow_result();
                            Task::batch(vec![
                                self.refresh_currency_exchange_task(),
                                self.update_tag_registry_task(),
                                self.save_bank_data_task(),
                                self.update_ring_parse_task(),
                                self.update_trend_parse_task(),
                                App::flag_finished_interaction_task(),
                            ])
                        }

                        _ => { App::flag_finished_interaction_task() }
                    }
                }
                
                else { App::flag_finished_interaction_task() }
            }
            
            SaveDataSignal::CancelImport => {
                self.save_state.update_import_data(None);
                self.app_state.update_page(Pages::Transactions);
                Task::none()
            }
            
            SaveDataSignal::OpenLegacyImportFilePicker => {
                Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .set_title("Import File")
                            .add_filter("txrctr", &["txrctr"])
                            .add_filter("All Files", &["*"])
                            .pick_file()
                            .await
                            .map(|f| f.path().to_path_buf())
                    },
                    |result| match result {
                        Some(path) => Signal::SaveDataSignal(SaveDataSignal::LegacyImportFileSelected(path)),
                        None => Signal::GeneralSignal(GeneralSignal::InvalidAction("No file selected".to_string())),
                    },
                )
            }
            
            SaveDataSignal::LegacyImportFileSelected(path) => {
                let legacy_import_data_result = load_legacy_from(&path);
                if let Pass(import_data) = legacy_import_data_result {
                    self.save_state.update_legacy_import_data(Some(import_data));
                    self.app_state.update_page(Pages::ConfirmLegacyImport);
                    Task::none()
                }
                else {
                    self.app_state.pass_error(&legacy_import_data_result);
                    self.save_state.update_legacy_import_data(None);
                    Task::none()
                }
            }
            
            SaveDataSignal::ConfirmLegacyImport => {
                if let Some(import_data) = self.save_state.legacy_import_data() {
                    self.bank.load_transactions(import_data.clone());
                    self.bank.init_filter_dates();
                    self.save_state.update_legacy_import_data(None);
                    self.app_state.update_page(Pages::Transactions);
                    
                    self.update_cash_flow_result();
                    Task::batch(vec![
                        self.refresh_currency_exchange_task(),
                        self.update_tag_registry_task(),
                        self.save_bank_data_task(),
                        self.update_ring_parse_task(),
                        self.update_trend_parse_task(),
                        App::flag_finished_interaction_task(),
                    ])
                }
                
                else { App::flag_finished_interaction_task() }
            }
            
            SaveDataSignal::CancelLegacyImport => {
                self.save_state.update_legacy_import_data(None);
                self.app_state.update_page(Pages::Transactions);
                Task::none()
            }
            
            SaveDataSignal::Backup => {
                self.backup_task()
            }
            
            SaveDataSignal::FinishedBackingup(backup_results) => {
                if backup_results.is_fail() { self.app_state.pass_error(&backup_results); }
                Task::none()
            }

            SaveDataSignal::OpenDataLocation => {
                let result = paths::open_data_location_file_explorer(Platforms::Desktop);
                if result.is_fail() { self.app_state.pass_error(&result); }
                Task::none()
            }
        }
    }

    /// Processes signals related to resolving merge conflicts.
    fn process_merge_conflict_signal(&mut self, signal: MergeConflictSignal) -> Task<Signal> {
        match signal {
            MergeConflictSignal::SelectQuantumTransactionVariant(quantum_transaction_id, variant_index) => {
                if let Some(builder) = self.app_state.merge_resolution_builder_mut() {
                    builder.select(quantum_transaction_id, variant_index);
                    Task::none()
                }
                else {
                    self.app_state.pass_error(&Schrod::<()>::new_fail("Tried to modify a merge conflict resolution with no builder!", "App::process_merge_conflict_signal() - SelectQuantumTransactionVariant"));
                    Task::none()
                }
            }
            
            MergeConflictSignal::SelectTagRegistryVariant(variant) => {
                if let Some(builder) = self.app_state.merge_resolution_builder_mut() {
                    builder.update_tag_registry_selection(variant);
                    Task::none()
                }
                else {
                    self.app_state.pass_error(&Schrod::<()>::new_fail("Tried to modify a merge conflict resolution with no builder!", "App::process_merge_conflict_signal() - SelectTagRegistryVariant"));
                    Task::none()
                }
            }
            
            MergeConflictSignal::SelectCurrencyExchangeVariant(variant) => {
                if let Some(builder) = self.app_state.merge_resolution_builder_mut() {
                    builder.update_currency_exchange_selection(variant);
                    Task::none()
                }
                else {
                    self.app_state.pass_error(&Schrod::<()>::new_fail("Tried to modify a merge conflict resolution with no builder!", "App::process_merge_conflict_signal() - SelectCurrencyExchangeVariant"));
                    Task::none()
                }
            }
            
            MergeConflictSignal::Build => {
                if let Some(builder) = self.app_state.merge_resolution_builder_mut() {
                    let resolution = builder.clone().build();
                    self.bank.force_update(resolution.clone());
                    self.app_state.update_merge_resolution_bulder(None);
                    self.app_state.update_page(Pages::Transactions);
                    
                    Task::batch(vec![
                        self.save_bank_data_task(),
                        self.update_tag_registry_task(),
                        self.update_trend_parse_task(),
                        self.update_ring_parse_task(),
                        self.refresh_currency_exchange_task(),
                        Task::done(Signal::MergeConflictSignal(MergeConflictSignal::SendReconciledMergeResolution)),
                        App::flag_finished_interaction_task(),
                    ])
                }
                else {
                    self.app_state.pass_error(&Schrod::<()>::new_fail("Tried to build a merge conflict resolution with no builder!", "App::process_merge_conflict_signal() - Build"));
                    Task::none()
                }
            }

            MergeConflictSignal::SendReconciledMergeResolution => {
                let reconciled_resolution = self.bank.pull_resolution();
                self.send_request_task(ClientRequest::ForceUpdate { resolution: reconciled_resolution })
            }
        }
    }
    
    /// Updates the `App` based on a given `Signal`.
    pub fn update(&mut self, signal: Signal) -> Task<Signal> {
        // does not allow any changes if the app did not save or load successfully
        if !self.save_state.saved_successfully() || !self.save_state.loaded_successfully() {
            return Task::none();
        }
    
        // if the app loaded successfully, the app runs as normal
        match signal {
            Signal::KeybindSignal(signal) => self.process_keybind_signal(signal),
            Signal::GeneralSignal(signal) => self.process_general_signal(signal),
            Signal::FilterSignal(signal) => self.process_filter_signal(signal),
            Signal::TransactionsPageSignal(signal) => self.process_transactions_page_signal(signal),
            Signal::AddTransactionSignal(signal) => self.process_add_transaction_signal(signal),
            Signal::EditTransactionSignal(signal) => self.process_edit_transaction_signal(signal),
            Signal::TagRegistrySignal(signal) => self.process_tag_registry_signal(signal),
            Signal::TrendsSignal(signal) => self.process_trends_signal(signal),
            //Signal::BitWalletsPageSignal(signal) => self.process_bit_wallets_page_signal(signal),
            //Signal::AddBitWalletSignal(signal) => self.process_add_bit_wallet_signal(signal),
            //Signal::EditBitWalletSignal(signal) => self.process_edit_bit_wallet_signal(signal),
            Signal::SettingsSignal(signal) => self.process_settings_signal(signal),
            Signal::SaveDataSignal(signal) => self.process_save_data_signal(signal),
            Signal::MergeConflictSignal(signal) => self.process_merge_conflict_signal(signal),
        }
    }
    
    /// Manages keybind input.
    pub fn subscription(&self) -> Subscription<Signal> {
        event::listen_with(|event, status, _window| {
            if status == event::Status::Captured { return None }
            
            match event {
                Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) => {
                    match key {
                        keyboard::Key::Named(Named::Tab) if modifiers.shift() => Some(Signal::KeybindSignal(KeybindSignal::FocusPrevious)),
                        keyboard::Key::Named(Named::Tab) => Some(Signal::KeybindSignal(KeybindSignal::FocusNext)),
                        
                        keyboard::Key::Character(c) => match c.as_str() {
                            "]" if modifiers.command() => Some(Signal::KeybindSignal(KeybindSignal::AdvanceDayKeybind)),
                            "[" if modifiers.command() => Some(Signal::KeybindSignal(KeybindSignal::RecedeDayKeybind)),
                            "'" if modifiers.command() => Some(Signal::KeybindSignal(KeybindSignal::AdvanceMonthKeybind)),
                            ";" if modifiers.command() => Some(Signal::KeybindSignal(KeybindSignal::RecedeMonthKeybind)),
                            "." if modifiers.command() => Some(Signal::KeybindSignal(KeybindSignal::AdvanceYearKeybind)),
                            "," if modifiers.command() => Some(Signal::KeybindSignal(KeybindSignal::RecedeYearKeybind)),
                            
                            "a" if modifiers.command() => Some(Signal::KeybindSignal(KeybindSignal::AddTransactionKeybind)),
                            
                            _ => None,
                        },
                        
                        _ => None,
                    }
                }
                _ => None,
            }
        })
    }

    /// Renders the `App`.
    #[must_use]
    pub fn view<'a>(&'a self) -> Element<'a, Signal> {
        // if critical errors were found, an error log page is displayed
        if !self.app_state.critical_errors().is_empty() {
            return critical_errors_page(self).into();
        }


        
        // shows the helping page if the user is requesting help
        if self.app_state.is_helping() {
            return help_page(self).into();
        }


        
        // runs the normal pages system if there are no critical errors
        // gets the additional content for the page header depending on the page
        #[allow(clippy::match_same_arms)]
        let header_content = match self.app_state.page() {
            Pages::Transactions => { vec![warning_flag_button(self), server_notification(self)] }
            Pages::AddingTransaction => { vec![] }
            Pages::EditingTransaction => { vec![] }
            Pages::Trends => { vec![server_notification(self)] }
            Pages::TagRegistry => { vec![] }
            Pages::Settings => { vec![server_notification(self)] }
            Pages::ConfirmImport => { vec![] }
            Pages::ConfirmLegacyImport => { vec![] }
            Pages::SyncSettings => { vec![go_back_to_settings_button(self), server_notification(self)] }
            Pages::WarningsPage => { vec![] }
            Pages::MinorErrorsPage => { vec![] }
            Pages::MergeConflictPage => { vec![build_resolution_button(self)] }
        };

        // a stack containing the header and the page content
        stack!(
            match self.app_state.page() {
                Pages::Transactions => { transactions_page(self) }
                Pages::AddingTransaction => { add_transaction_page(self) }
                Pages::EditingTransaction => { edit_transaction_page(self) }
                Pages::Trends => { trends_page(self) }
                Pages::TagRegistry => { tag_registry_page(self) }
                //Pages::BitWallets => { bit_wallets_page(self) }
                //Pages::AddingBitWallet => { add_bit_wallet_page(self) }
                //Pages::EditingBitWallet => { edit_bit_wallet_page(self) }
                Pages::Settings => { settings_page(self) }
                Pages::ConfirmImport => { confirm_import_page(self) }
                Pages::ConfirmLegacyImport => { confirm_legacy_import_page(self) }
                Pages::SyncSettings => { sync_page(self) }
                Pages::WarningsPage => { warnings_page(self) }
                Pages::MinorErrorsPage => { minor_errors_page(self) }
                Pages::MergeConflictPage => { merge_conflict_page(self) }
            },

            BasicPageHeader::new()
                .additional_content(header_content)
                .build(self),
        ).into()
    }



    // basic utilities
    /// Updates the material theme of the `App`.
    pub fn update_material_theme(&mut self, new_theme_selection: MaterialTheme) {
        self.app_state.update_material_theme(new_theme_selection);
        self.app_state.update_iced_theme(generate_iced_palette(new_theme_selection));
    }

    /// Returns a `Task` that backs up persistent data to the disk.
    pub fn flag_finished_interaction_task() -> Task<Signal> {
        tracing::info!("Finished user interaction.");
        
        Task::stream(iced::stream::channel(16, move |mut sender: Sender<Signal>| async move {
            sender.send(Signal::GeneralSignal(GeneralSignal::FinishedInteraction)).await.ok();
        }))
    }

    /// Returns a `Task` that sends a request to the sync server (optional feature).
    pub fn send_request_task(&self, request: ClientRequest) -> Task<Signal> {
        // only runs if sync is enabled
        if !self.app_state.sync() { return Task::none() }

        tracing::info!("Sending request: {}", request.com_details());
        
        let address = self.app_state.server_address();
        let token = self.app_state.token();
        
        Task::stream(iced::stream::channel(16, move |mut sender: Sender<Signal>| async move {
            let interaction = client_controller::send(&format!("{address}{DEFAULT_ROUTE}"), &token, request).await;
            sender.send(Signal::GeneralSignal(GeneralSignal::ParseServerInteraction(interaction))).await.ok();
        }))
    }



    // data parsing utilities
    /// Updates the `cash_flow_result` for the `App`.
    fn update_cash_flow_result(&mut self) {
        let new_cash_flow_result = CashFlow::new(&self.bank, &self.bank.get_filtered_ids(Filters::Primary));
        if new_cash_flow_result.is_fail() { self.app_state.pass_error(&new_cash_flow_result.clone()); }
        self.bank_state.update_cash_flow_result(new_cash_flow_result);
    }
    
    /// Updates the `ring_parse_result`s for the earning and spending rings.
    fn update_ring_parse_results(&mut self) {
        let new_earning_ring_parse_result = RingParse::new(&self.bank, Filters::Primary, FlowDirections::Earning);
        if new_earning_ring_parse_result.is_fail() { self.app_state.pass_error(&new_earning_ring_parse_result.clone()); }
        self.ring_chart_state.update_earning_result(new_earning_ring_parse_result);
        
        let new_spending_ring_parse_result = RingParse::new(&self.bank, Filters::Primary, FlowDirections::Spending);
        if new_spending_ring_parse_result.is_fail() { self.app_state.pass_error(&new_spending_ring_parse_result.clone()); }
        self.ring_chart_state.update_spending_result(new_spending_ring_parse_result);
    }

    /// Returns a `Task` that updates the `RingParse` results for the earning and spending rings.
    fn update_ring_parse_task(&mut self) -> Task<Signal> {
        tracing::info!("Updating ring parse...");
        
        self.update_ring_parse_results();
        
        let earning_ring_parse_result = self.ring_chart_state.earning_result().clone();
        let spending_ring_parse_result = self.ring_chart_state.spending_result().clone();
        let theme = self.app_state.material_theme_material_ui();
        
        Task::stream(iced::stream::channel(16, move |mut sender: Sender<Signal>| async move {
            sender.send(Signal::TransactionsPageSignal(TransactionsPageSignal::StartedRenderingRingCharts)).await.ok();
            
            let new_earning_ring_parse_result = match earning_ring_parse_result {
                Pass(earning_ring_parse) => RingParse::get_rendered(earning_ring_parse, theme).await,
                Fail(_) => (earning_ring_parse_result, Schrod::new_fail("Cannot rerender failed Ring Parse result!", "App::update_ring_parse_task()")),
            };
            
            let new_spending_ring_parse_result = match spending_ring_parse_result {
                Pass(spending_ring_parse) => RingParse::get_rendered(spending_ring_parse, theme).await,
                Fail(_) => (spending_ring_parse_result, Schrod::new_fail("Cannot rerender failed Ring Parse result!", "App::update_ring_parse_task()")),
            };
            
            sender.send(Signal::TransactionsPageSignal(TransactionsPageSignal::FinishedRenderingRingCharts(Box::new(new_earning_ring_parse_result), Box::new(new_spending_ring_parse_result)))).await.ok();
        }))
    }

    /// Updates the `trend_parse_result`.
    fn update_trend_parse_result(&mut self) {
        let transactions = self.bank.get_ledger();
        let new_trend_parse_result = TrendParse::new(
            &self.bank,
            transactions,
            self.trends_state.show_balance_line(),
            self.trends_state.tags(),
            self.trends_state.interval(),
            self.trends_state.last_trending_date(),
            self.trends_state.length(),
        );
        if new_trend_parse_result.is_fail() { self.app_state.pass_error(&new_trend_parse_result.clone()); }
        self.trends_state.update_trend_parse_result(new_trend_parse_result);
    }
    
    /// Returns a `Task` that updates the `TrendParse` result.
    fn update_trend_parse_task(&mut self) -> Task<Signal> {
        tracing::info!("Updating trend parse...");
        
        self.update_trend_parse_result();

        if self.trends_state.trend_parse_result().is_fail() {
            Task::stream(iced::stream::channel(16, move |mut sender: Sender<Signal>| async move {
                sender.send(Signal::TrendsSignal(TrendsSignal::FailedToRenderTrendParse)).await.ok();
            }))
        }

        else {
            let mut trend_parse = self.trends_state.trend_parse_result().clone().wont_fail("This is past an is_fail() guard clause.", "App::update_trend_parse_task()");
            let tag_resistry_copy = self.bank.tag_registry.clone();
            let theme = self.app_state.material_theme_material_ui();
            
            Task::stream(iced::stream::channel(16, move |mut sender: Sender<Signal>| async move {
                sender.send(Signal::TrendsSignal(TrendsSignal::StartedRenderingTrendParse)).await.ok();
            
                let render_result = trend_parse.render(&tag_resistry_copy, theme);
                sender.send(Signal::TrendsSignal(TrendsSignal::FinishedRenderingTrendParse(trend_parse, render_result))).await.ok();
            }))
        }
    }
    
    /// Returns a `Task` that refreshes the `ExchangeRates` in the `CurrencyExchange` based
    /// on their ages and all the `Currency`s used by the `Bank`.
    fn refresh_currency_exchange_task(&mut self) -> Task<Signal> {
        tracing::info!("Refreshing currency exchange...");

        let mut currency_exchange = self.bank.currency_exchange.clone();
        let ledger_copy = self.bank.get_ledger_copy();
        
        Task::stream(iced::stream::channel(16, move |mut sender: Sender<Signal>| async move {
            let refresh_result = currency_exchange.refresh(ledger_copy).await;
            sender.send(Signal::GeneralSignal(GeneralSignal::FinishedUpdatingCurrencyExchange(currency_exchange, refresh_result))).await.ok();
        }))
    }
    
    /// Returns a `Task` that updates the `TagRegistry` based on the current `Tag`s in the `Bank`.
    fn update_tag_registry_task(&mut self) -> Task<Signal> {
        tracing::info!("Updating tag registry...");
        
        let mut tag_registry = self.bank.tag_registry.clone();
        self.bank.verify_filtered_tags();
        let tags = self.bank.get_tags();
        
        Task::stream(iced::stream::channel(16, move |mut sender: Sender<Signal>| async move {
            tag_registry.update_registry(tags);
            sender.send(Signal::GeneralSignal(GeneralSignal::FinishedUpdatingTagRegistry(tag_registry))).await.ok();
        }))
    }



    // save data utilities
    /// Returns a `Task` that saves persistent `App` data to the disk.
    fn save_preferences_task(&mut self) -> Task<Signal> {
        tracing::info!("Saving preferences...");
        
        let app_data = SaveData::Preferences {
            theme: self.app_state.material_theme_material_ui(),
            sync: self.app_state.sync(),
            server_address: self.app_state.server_address(),
            developer_mode: self.app_state.developer_mode(),
        };
        
        Task::stream(iced::stream::channel(16, move |mut sender: Sender<Signal>| async move {
            let app_data_save_result = app_data.save(SaveDataType::Preferences, Platforms::Desktop).await;
            
            sender.send(Signal::SaveDataSignal(SaveDataSignal::FinishedSavingAppData(app_data_save_result))).await.ok();
        }))
    }
    
    /// Returns a `Task` that saves persistent `Bank` data to the disk.
    fn save_bank_data_task(&mut self) -> Task<Signal> {
        tracing::info!("Saving bank data...");
        
        let bank_data = SaveData::BankData {
            history: self.bank.get_history(),
            transactions: self.bank.get_ledger_copy(),
            currency_exchange: self.bank.currency_exchange.clone(),
            tag_registry: self.bank.tag_registry.clone(),
        };
        
        Task::stream(iced::stream::channel(16, move |mut sender: Sender<Signal>| async move {
            let bank_data_save_result = bank_data.save(SaveDataType::BankData, Platforms::Desktop).await;
            
            sender.send(Signal::SaveDataSignal(SaveDataSignal::FinishedSavingBankData(bank_data_save_result))).await.ok();
        }))
    }
    
    /// Returns a `Task` that saves persistent sync authentication data to the disk.
    fn save_auth_data(&mut self) -> Task<Signal> {
        tracing::info!("Saving auth data...");
        
        let auth_data = SaveData::AuthData { token: self.app_state.token() };
        
        Task::stream(iced::stream::channel(16, move |mut sender: Sender<Signal>| async move {
            let auth_data_save_result = auth_data.save(SaveDataType::AuthData, Platforms::Desktop).await;
            
            sender.send(Signal::SaveDataSignal(SaveDataSignal::FinishedSavingAppData(auth_data_save_result))).await.ok();
        }))
    }
    
    /// Returns a `Task` that backs up persistent data to the disk.
    fn backup_task(&mut self) -> Task<Signal> {
        tracing::info!("Saving data backup...");
        
        let save_data = SaveData::BankData {
            history: self.bank.get_history(),
            transactions: self.bank.get_ledger_copy(),
            currency_exchange: self.bank.currency_exchange.clone(),
            tag_registry: self.bank.tag_registry.clone(),
        };
        
        Task::stream(iced::stream::channel(16, move |mut sender: Sender<Signal>| async move {
            let backup_result = save_data.backup(Platforms::Desktop).await;
            
            sender.send(Signal::SaveDataSignal(SaveDataSignal::FinishedBackingup(backup_result))).await.ok();
        }))
    }
}