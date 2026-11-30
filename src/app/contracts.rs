//! Directory request, status, and error types shared by application features.

pub use super::routing::{
    ObjectAction, WindowCommand, WindowRequest, WindowResult, WindowRoute, WindowRouteId,
    WindowTarget,
};
pub use crate::domain::{
    Ace, AceType, AdAttributes, AttributeValue, BitlockerKeyInfo, DomainInfo, EffectiveAccess,
    Entry, FsmoRoles, GroupScope, GroupType, ObjectId, ObjectKind, SavedQuery, SecurityDescriptor,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SessionId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RequestId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ContainerId(pub ObjectId);

impl From<ObjectId> for ContainerId {
    fn from(id: ObjectId) -> Self {
        Self(id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchScope {
    pub container: ContainerId,
    pub subtree: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchKind {
    Any,
    UsersContactsAndGroups,
    Computers,
    SharedFolders,
    Printers,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchSpec {
    Quick {
        query: String,
    },
    Criteria {
        scope: SearchScope,
        kind: SearchKind,
        name: String,
        description: String,
    },
    Ldap {
        scope: SearchScope,
        expression: String,
    },
}

#[derive(Clone, Default, PartialEq)]
pub struct EntryPatch {
    /// Full replacement for forms that save a complete attribute set.
    pub attributes: Option<AdAttributes>,
    /// Individual fields override the replacement when both are specified.
    pub description: Option<String>,
    pub office: Option<String>,
    pub telephone_number: Option<String>,
    pub title: Option<String>,
    pub department: Option<String>,
    pub company: Option<String>,
    pub manager: Option<Option<ObjectId>>,
    pub pwd_never_expires: Option<bool>,
    pub is_disabled: Option<bool>,
    pub street_address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub postal_code: Option<String>,
    pub country: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeleteMode {
    ObjectOnly,
    ExplicitSubtree,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadState<T> {
    Idle,
    Loading,
    Ready(T),
    Empty(EmptyReason),
    Failed(AppError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmptyReason {
    ContainerEmpty,
    FilterNoMatches,
    SearchNoMatches,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SubmitState {
    Idle,
    Pending,
    Failed(AppError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectoryOperation {
    Root,
    Children,
    Lookup,
    Find,
    DomainInfo,
    CalculateEffectiveAccess,
    SavedQueries,
    Update,
    CreateEntry,
    ResetPassword,
    SetEnabled,
    Rename,
    MoveEntry,
    Delete,
    AddMember,
    RemoveMember,
    TransferFsmoRole,
    RaiseDfl,
    SetActiveDc,
    AddSavedQuery,
    RenameSavedQuery,
    MoveSavedQueryFolder,
    DeleteSavedQuery,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectoryErrorCode {
    NotFound,
    Conflict,
    PermissionDenied,
    ProtectedObject,
    ContainerNotEmpty,
    Unsupported,
    Unavailable,
    Unexpected,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectoryError {
    pub operation: DirectoryOperation,
    pub code: DirectoryErrorCode,
    pub request_id: Option<RequestId>,
}

impl DirectoryError {
    pub fn new(operation: DirectoryOperation, code: DirectoryErrorCode) -> Self {
        Self {
            operation,
            code,
            request_id: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppError {
    FeatureUnavailable(ApplicationFeature),
    Validation {
        field: ValidationField,
        reason: ValidationReason,
    },
    NotFound {
        id: ObjectId,
    },
    OperationFailed {
        operation: DirectoryOperation,
        code: DirectoryErrorCode,
        recovery: Recovery,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApplicationFeature {
    Catalog,
    Properties,
    Search,
    Operations,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidationField {
    Name,
    Target,
    SearchCriteria,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidationReason {
    Required,
    Invalid,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recovery {
    CorrectInput,
    Refresh,
    Retry,
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowId(pub u64);

pub enum AppCommand {
    Catalog(CatalogCommand),
    Properties(PropertiesCommand),
    Search(SearchCommand),
    Operations(OperationsCommand),
    Window(WindowCommand),
}

pub enum CatalogCommand {
    Refresh,
    Browse(ObjectId),
    Back,
    Forward,
    Filter(KindFilter),
    Select { id: ObjectId, mode: SelectionMode },
    ClearSelection,
    Search(String),
    Sort(SortKey),
    SetAdvanced(bool),
    ToggleBranch(ObjectId),
    RequestDeleteSelection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionMode {
    Replace,
    Toggle,
    Range,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortKey {
    #[default]
    Name,
    Kind,
    Description,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KindFilter {
    #[default]
    All,
    User,
    Group,
    Computer,
    Ou,
}

pub enum PropertiesCommand {
    Open {
        window: WindowId,
        id: ObjectId,
    },
    Apply {
        window: WindowId,
        changes: EntryPatch,
    },
    Edit {
        window: WindowId,
        changes: EntryPatch,
    },
    Accept {
        window: WindowId,
        changes: EntryPatch,
    },
    Cancel {
        window: WindowId,
    },
}

pub enum SearchCommand {
    Run(SearchSpec),
    Clear,
    ResolveNames { origin: WindowId, input: String },
    AcceptResolved { origin: WindowId },
}

pub enum OperationsCommand {
    StoreSelection {
        ids: Vec<ObjectId>,
        cut: bool,
    },
    PasteSelection {
        target: ObjectId,
    },
    ToggleAccount {
        id: ObjectId,
    },
    SaveDescription {
        id: ObjectId,
        value: String,
    },
    RequestBulkDelete {
        origin: WindowId,
        ids: Vec<ObjectId>,
    },
    ConfirmBulkDelete {
        request: RequestId,
    },
    CancelBulkDelete {
        request: RequestId,
    },
    OpenCreate {
        parent: ObjectId,
        kind: ObjectKind,
    },
    NextCreate {
        window: WindowId,
    },
    SubmitCreate {
        window: WindowId,
    },
    OpenObjectAction {
        id: ObjectId,
        action: ObjectAction,
    },
    SubmitObjectAction {
        window: WindowId,
    },
    OpenDomainAction {
        container: ObjectId,
        action: DomainAction,
    },
    SubmitDomainAction {
        window: WindowId,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DomainAction {
    Fsmo,
    RaiseFunctionalLevel,
    Delegate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogRow {
    pub id: ObjectId,
    pub kind: ObjectKind,
    pub name: String,
    pub description: String,
}

impl From<Entry> for CatalogRow {
    fn from(entry: Entry) -> Self {
        Self {
            id: entry.id,
            kind: entry.kind,
            name: entry.name,
            description: entry.description,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogSnapshot {
    pub container: Option<ContainerId>,
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub filter: KindFilter,
    pub selected: Vec<ObjectId>,
    pub selection_anchor: Option<ObjectId>,
    pub counts: [usize; 3],
    pub path: Vec<CatalogPathItem>,
    pub tree: Vec<CatalogBranch>,
    pub query: String,
    pub sort: SortKey,
    pub ascending: bool,
    pub rows: LoadState<Vec<CatalogRow>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogPathItem {
    pub id: ObjectId,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogBranch {
    pub container: CatalogPathItem,
    pub depth: usize,
    pub expanded: bool,
    pub expandable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PropertiesSnapshot {
    pub window: WindowId,
    pub entry: CatalogRow,
    pub description_draft: String,
    pub fields: EditableProperties,
    pub dirty: bool,
    pub submit: SubmitState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditableProperties {
    pub display_name: String,
    pub mail: String,
    pub telephone_number: String,
    pub office: String,
    pub title: String,
    pub department: String,
    pub company: String,
    pub manager: Option<ObjectId>,
}

impl From<&AdAttributes> for EditableProperties {
    fn from(attributes: &AdAttributes) -> Self {
        Self {
            display_name: attributes.display_name.clone(),
            mail: attributes.mail.clone(),
            telephone_number: attributes.telephone_number.clone(),
            office: attributes.office.clone(),
            title: attributes.title.clone(),
            department: attributes.department.clone(),
            company: attributes.company.clone(),
            manager: attributes.manager.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FindSnapshot {
    pub criteria: Option<SearchSpec>,
    pub results: LoadState<Vec<CatalogRow>>,
    pub resolved_names: Vec<ResolvedName>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedName {
    pub input: String,
    pub object: Option<CatalogRow>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OperationSnapshot {
    pub window: WindowId,
    pub target: Option<ObjectId>,
    pub step: Option<u8>,
    pub load: LoadState<()>,
    pub submit: SubmitState,
    pub details: OperationDetails,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OperationDetails {
    Form,
    BulkDelete {
        targets: Vec<CatalogPathItem>,
        deleted: Option<usize>,
    },
    Domain {
        settings: DomainInfo,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppEffect {
    DirectoryChanged,
    DirectoryFeedback(DirectoryFeedback),
    ShowError(AppError),
    OpenWindow(WindowRoute),
    CloseWindowRoute(WindowRouteId),
    WindowResult {
        route: WindowRouteId,
        result: WindowResult,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DirectoryFeedback {
    SelectionStored { count: usize, cut: bool },
    ObjectsMoved { count: usize },
    AccountChanged { name: String, enabled: bool },
    DescriptionSaved,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct AppUpdate {
    pub catalog: Option<CatalogSnapshot>,
    pub properties: Option<PropertiesSnapshot>,
    pub find: Option<FindSnapshot>,
    pub operation: Option<OperationSnapshot>,
    pub effects: Vec<AppEffect>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogReadRequest {
    pub session_id: SessionId,
    pub request_id: RequestId,
    /// None asks the provider for its root container.
    pub container: Option<ContainerId>,
}

pub struct CatalogReadResult {
    pub container: ContainerId,
    pub rows: Vec<CatalogRow>,
}

pub struct Completion {
    pub session_id: SessionId,
    pub request_id: RequestId,
    pub result: CompletionResult,
}

pub enum CompletionResult {
    Catalog(Result<CatalogReadResult, DirectoryError>),
    Window(WindowResult),
}
