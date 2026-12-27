// Objects exposed to QML (module Fili.Files): FolderModel, the list of the folder shown (navigation, history, sort,
// opening, live update by inotify, operations: copy/cut/paste in the background, trash,
// rename, undo); Fili, the environment (live theme, translations, places of the sidebar).
#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++Qt" {
        include!(<QtCore/QAbstractListModel>);
        #[qobject]
        type QAbstractListModel;
    }

    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;
    }

    extern "RustQt" {
        #[qobject]
        #[base = QAbstractListModel]
        #[qml_element]
        #[qproperty(QString, path, READ, NOTIFY = changed)]
        #[qproperty(bool, show_hidden, cxx_name = "showHidden", READ, NOTIFY = changed)]
        #[qproperty(i32, sort_key, cxx_name = "sortKey", READ, NOTIFY = changed)]
        #[qproperty(bool, sort_desc, cxx_name = "sortDesc", READ, NOTIFY = changed)]
        #[qproperty(bool, can_back, cxx_name = "canBack", READ, NOTIFY = changed)]
        #[qproperty(bool, can_forward, cxx_name = "canForward", READ, NOTIFY = changed)]
        #[qproperty(QString, status, READ, NOTIFY = changed)]
        #[qproperty(QString, error, READ, NOTIFY = changed)]
        #[qproperty(QString, filter, READ, NOTIFY = changed)]
        // Title of the results shown in place of the folder content (empty: normal folder)
        #[qproperty(QString, results, READ, NOTIFY = changed)]
        // Folder to show in the breadcrumb and the title: the common folder of the results, else the folder shown
        #[qproperty(QString, shown, READ, NOTIFY = changed)]
        #[qproperty(bool, busy, READ, NOTIFY = changed)]
        #[qproperty(bool, indexing, READ, NOTIFY = changed)]
        // Progress of the operation in progress (0 to 1), -1 while the total is not known
        #[qproperty(f64, progress, READ, NOTIFY = changed)]
        #[qproperty(QString, job, READ, NOTIFY = changed)]
        #[qproperty(bool, in_trash, cxx_name = "inTrash", READ, NOTIFY = changed)]
        #[qproperty(bool, can_paste, cxx_name = "canPaste", READ, NOTIFY = changed)]
        #[qproperty(bool, can_undo, cxx_name = "canUndo", READ, NOTIFY = changed)]
        type FolderModel = super::FolderModelRust;

        #[qsignal]
        fn changed(self: Pin<&mut FolderModel>);
        // The folder content changed on disk (or after an operation): the view puts its selection back in place
        #[qsignal]
        fn reloaded(self: Pin<&mut FolderModel>);
        // The column view: the folders of its other columns (one path per line, "" for none) and their change on disk
        #[qinvokable]
        #[cxx_name = "watchColumns"]
        fn watch_columns(self: Pin<&mut FolderModel>, paths: &QString);
        #[qsignal]
        #[cxx_name = "columnsChanged"]
        fn columns_changed(self: Pin<&mut FolderModel>);
        // A name already exists in the destination: the view asks what to do (resolveConflict); names = one name per line
        #[qsignal]
        fn conflict(self: Pin<&mut FolderModel>, names: &QString, dest: &QString);

        // The recursive index of the folder is ready: the search covers all levels
        #[qsignal]
        #[cxx_name = "indexReady"]
        fn index_ready(self: Pin<&mut FolderModel>);
        // Thumbnail of this file ready (generated in the background)
        #[qsignal]
        #[cxx_name = "thumbReady"]
        fn thumb_ready(self: Pin<&mut FolderModel>, path: &QString);
        // The pointer is on a video (scrub) or left it (scrubStop): its pictures are made while it stays
        #[qinvokable]
        fn scrub(self: Pin<&mut FolderModel>, path: &QString);
        #[qinvokable]
        #[cxx_name = "scrubStop"]
        fn scrub_stop(self: &FolderModel);
        // `count` of the `total` pictures of this video are in `dir`
        #[qsignal]
        #[cxx_name = "scrubReady"]
        fn scrub_ready(
            self: Pin<&mut FolderModel>,
            path: &QString,
            dir: &QString,
            count: i32,
            total: i32,
        );

        // Moves return the row to select next (-1: nothing changed)
        #[qinvokable]
        fn go(self: Pin<&mut FolderModel>, path: &QString) -> i32;
        // Shows a list of files (paths separated by line breaks) in place of the folder, under a title
        #[qinvokable]
        #[cxx_name = "showResults"]
        fn show_results(self: Pin<&mut FolderModel>, title: &QString, paths: &QString);
        // Goes back to the folder content
        // "Network" place: connected servers and shares (gvfs, NFS, CIFS, sshfs), under their readable name
        #[qinvokable]
        #[cxx_name = "showNetwork"]
        fn show_network(self: Pin<&mut FolderModel>, title: &QString);
        // The shares of a server as folders (base = "smb://user@host/", one name per line): opening one connects it
        #[qinvokable]
        #[cxx_name = "showShares"]
        fn show_shares(
            self: Pin<&mut FolderModel>,
            title: &QString,
            base: &QString,
            names: &QString,
        );
        // A row that is a network address was opened: the window connects it (then opens the folder)
        #[qsignal]
        #[cxx_name = "connectRequested"]
        fn connect_requested(self: Pin<&mut FolderModel>, uri: &QString);
        #[qinvokable]
        #[cxx_name = "closeResults"]
        fn close_results(self: Pin<&mut FolderModel>);
        #[qinvokable]
        fn activate(self: Pin<&mut FolderModel>, row: i32) -> i32;
        #[qinvokable]
        fn up(self: Pin<&mut FolderModel>) -> i32;
        #[qinvokable]
        fn back(self: Pin<&mut FolderModel>) -> i32;
        #[qinvokable]
        fn forward(self: Pin<&mut FolderModel>) -> i32;
        #[qinvokable]
        fn refresh(self: Pin<&mut FolderModel>, row: i32) -> i32;
        #[qinvokable]
        #[cxx_name = "sortBy"]
        fn sort_by(self: Pin<&mut FolderModel>, key: i32, row: i32) -> i32;
        #[qinvokable]
        #[cxx_name = "toggleHidden"]
        fn toggle_hidden(self: Pin<&mut FolderModel>, row: i32) -> i32;
        // Keep only the names that contain this text (empty: everything)
        #[qinvokable]
        #[cxx_name = "setPickFilter"]
        fn set_pick_filter(self: Pin<&mut FolderModel>, index: i32);
        #[qinvokable]
        #[cxx_name = "setFilter"]
        fn set_filter(self: Pin<&mut FolderModel>, text: &QString);
        // The user is working with the search results (pointer, scroll, selection): they stop moving, what is
        // found next goes to the end, until the text searched changes
        #[qinvokable]
        fn hold(self: Pin<&mut FolderModel>);
        #[qinvokable]
        fn quicklook(self: &FolderModel, path: &QString);
        #[qinvokable]
        fn find(self: &FolderModel, prefix: &QString) -> i32;
        #[qinvokable]
        #[cxx_name = "pathAt"]
        fn path_at(self: &FolderModel, row: i32) -> QString;
        // Row carrying this name (-1: absent)
        #[qinvokable]
        #[cxx_name = "rowOf"]
        fn find_name(self: &FolderModel, name: &QString) -> i32;
        #[qinvokable]
        fn has(self: &FolderModel, path: &QString) -> bool;
        // Clears the error message (a ctl command then reads whether it failed)
        #[qinvokable]
        #[cxx_name = "clearError"]
        fn clear_error(self: Pin<&mut FolderModel>);
        // Paths (one per line) of the rows shown whose name matches the pattern (* and ?), or that have the same type
        // as the given paths
        #[qinvokable]
        fn matching(self: &FolderModel, pattern: &QString) -> QString;
        // The search text with a filter chosen in a column header
        #[qinvokable]
        #[cxx_name = "withFilter"]
        fn with_filter(self: &FolderModel, text: &QString, filter: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "sameKind"]
        fn same_kind(self: &FolderModel, paths: &QString) -> QString;
        // Description of the selection for the status bar (one item: name and size or content)
        #[qinvokable]
        fn describe(self: &FolderModel, paths: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "pathIsDir"]
        fn path_is_dir(self: &FolderModel, path: &QString) -> bool;
        // Operations: paths are separated by line breaks; the return values are the row to select
        // next (-1: none). Errors go to the status bar (error).
        #[qinvokable]
        fn uris(self: &FolderModel, paths: &QString) -> QString;
        #[qinvokable]
        fn copy(self: Pin<&mut FolderModel>, paths: &QString);
        #[qinvokable]
        fn cut(self: Pin<&mut FolderModel>, paths: &QString);
        #[qinvokable]
        fn paste(self: Pin<&mut FolderModel>);
        // Reads the system clipboard again (are there files in it?) for canPaste
        #[qinvokable]
        #[cxx_name = "refreshPaste"]
        fn refresh_paste(self: Pin<&mut FolderModel>);
        // Answer to `conflict`: "replace" (the old one goes to the trash), "both" ("copy" suffix), "skip", "cancel"
        #[qinvokable]
        #[cxx_name = "resolveConflict"]
        fn resolve_conflict(self: Pin<&mut FolderModel>, choice: &QString);
        #[qinvokable]
        #[cxx_name = "dropItems"]
        fn drop_items(self: Pin<&mut FolderModel>, urls: &QString, dest: &QString, copy: bool);
        #[qinvokable]
        fn trash(self: Pin<&mut FolderModel>, paths: &QString, row: i32) -> i32;
        #[qinvokable]
        #[cxx_name = "putBack"]
        fn put_back(self: Pin<&mut FolderModel>, paths: &QString, row: i32) -> i32;
        #[qinvokable]
        #[cxx_name = "emptyTrash"]
        fn empty_trash(self: Pin<&mut FolderModel>);
        #[qinvokable]
        fn rename(self: Pin<&mut FolderModel>, path: &QString, name: &QString) -> i32;
        #[qinvokable]
        #[cxx_name = "newFolder"]
        fn new_folder(self: Pin<&mut FolderModel>) -> i32;
        #[qinvokable]
        #[cxx_name = "newFile"]
        fn new_file(self: Pin<&mut FolderModel>) -> i32;
        #[qinvokable]
        fn undo(self: Pin<&mut FolderModel>);
        // canUndo again from the operations of the other views (panes, windows)
        #[qinvokable]
        #[cxx_name = "syncShared"]
        fn sync_shared(self: Pin<&mut FolderModel>);
        // Applications to open this file, as JSON: [{id, name}] (the preferred one first)
        #[qinvokable]
        #[cxx_name = "openWithList"]
        fn open_with_list(self: &FolderModel, path: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "openWith"]
        fn open_with(self: &FolderModel, id: &QString, path: &QString);
        // Every installed application, as JSON: [{id, name}] (the "Other…" dialog)
        #[qinvokable]
        #[cxx_name = "openWithAll"]
        fn open_with_all(self: &FolderModel) -> QString;
        // Readable type of the file ("PNG image"), for the "always open this type" choice
        #[qinvokable]
        #[cxx_name = "openWithKind"]
        fn open_with_kind(self: &FolderModel, path: &QString) -> QString;
        // Makes the application the default one of the file's type (mimeapps.list); true if it worked
        #[qinvokable]
        #[cxx_name = "openWithRemember"]
        fn open_with_remember(self: &FolderModel, id: &QString, path: &QString, edit: bool)
        -> bool;
        // Editors for this file, as JSON: [{id, name}] (the preferred one first)
        #[qinvokable]
        #[cxx_name = "editWithList"]
        fn edit_with_list(self: &FolderModel, path: &QString) -> QString;
        // All the paths are archives that extract can open
        #[qinvokable]
        #[cxx_name = "allArchives"]
        fn all_archives(self: &FolderModel, paths: &QString) -> bool;
        #[qinvokable]
        fn extract(self: Pin<&mut FolderModel>, paths: &QString, password: &QString);
        // An archive asks for a password (or the given password is wrong): the view asks for it, then calls extract again with these archives
        #[qsignal]
        #[cxx_name = "passwordNeeded"]
        fn password_needed(self: Pin<&mut FolderModel>, paths: &QString, wrong: bool);
        // Name proposed by the compression panel (without extension)
        #[qinvokable]
        #[cxx_name = "archiveName"]
        fn archive_name(self: &FolderModel, paths: &QString) -> QString;
        // Compresses with the choices of the panel: name (without extension), format, level (fast|normal|best), without hidden files
        #[qinvokable]
        fn compress(
            self: Pin<&mut FolderModel>,
            paths: &QString,
            name: &QString,
            format: &QString,
            level: &QString,
            skip_hidden: bool,
            password: &QString,
        );
        #[qinvokable]
        fn cancel(self: Pin<&mut FolderModel>);
        // Bulk rename (modes replace, number, case; see ops::bulk_name). The preview returns JSON
        // [{from, to, ok, same}] in display order (ok = valid and free name); the application renames what changes
        #[qinvokable]
        #[cxx_name = "bulkPreview"]
        fn bulk_preview(
            self: &FolderModel,
            paths: &QString,
            mode: &QString,
            a: &QString,
            b: &QString,
            start: i32,
        ) -> QString;
        #[qinvokable]
        #[cxx_name = "bulkApply"]
        fn bulk_apply(
            self: Pin<&mut FolderModel>,
            paths: &QString,
            mode: &QString,
            a: &QString,
            b: &QString,
            start: i32,
        ) -> bool;
        // Tasks in progress and waiting (JSON [{label, progress}], progress -2 = waiting) and cancelling one of them
        #[qinvokable]
        fn tasks(self: &FolderModel) -> QString;
        #[qinvokable]
        #[cxx_name = "cancelTask"]
        fn cancel_task(self: Pin<&mut FolderModel>, index: i32);
        // Copy in the same folder (name "copy")
        #[qinvokable]
        fn duplicate(self: Pin<&mut FolderModel>, paths: &QString);
        // Terminal in that folder, else in the folder shown ($TERMINAL, xdg-terminal-exec or the first known terminal)
        #[qinvokable]
        fn terminal(self: &FolderModel, path: &QString);
        // Info on one or several items, as JSON: [[label, value]]; the size of folders follows through infoSize
        #[qinvokable]
        fn info(self: &FolderModel, paths: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "startInfoSize"]
        fn start_info_size(self: Pin<&mut FolderModel>, paths: &QString);
        #[qsignal]
        #[cxx_name = "infoSize"]
        fn info_size(self: Pin<&mut FolderModel>, text: &QString);
        // SHA-256 digest of a file, computed separately (sha256sum), returned through infoHash
        #[qinvokable]
        #[cxx_name = "startInfoHash"]
        fn start_info_hash(self: Pin<&mut FolderModel>, path: &QString);
        #[qsignal]
        #[cxx_name = "infoHash"]
        fn info_hash(self: Pin<&mut FolderModel>, text: &QString);
        // Permissions (rwx, 0..511) of a file or folder we own, -1 otherwise (link, other owner)
        #[qinvokable]
        #[cxx_name = "permMode"]
        fn perm_mode(self: &FolderModel, path: &QString) -> i32;
        // Changes the permissions (undoable); returns the text "rwxr-xr-x (755)", empty on failure
        #[qinvokable]
        #[cxx_name = "setPerm"]
        fn set_perm(self: Pin<&mut FolderModel>, path: &QString, mode: i32) -> QString;
    }

    unsafe extern "RustQt" {
        #[inherit]
        #[cxx_name = "beginInsertRows"]
        unsafe fn begin_insert_rows(
            self: Pin<&mut FolderModel>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );
        #[inherit]
        #[cxx_name = "endInsertRows"]
        unsafe fn end_insert_rows(self: Pin<&mut FolderModel>);
        #[inherit]
        #[cxx_name = "beginRemoveRows"]
        unsafe fn begin_remove_rows(
            self: Pin<&mut FolderModel>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );
        #[inherit]
        #[cxx_name = "endRemoveRows"]
        unsafe fn end_remove_rows(self: Pin<&mut FolderModel>);
    }

    unsafe extern "RustQt" {
        #[inherit]
        #[cxx_name = "beginResetModel"]
        unsafe fn begin_reset_model(self: Pin<&mut FolderModel>);
        #[inherit]
        #[cxx_name = "endResetModel"]
        unsafe fn end_reset_model(self: Pin<&mut FolderModel>);
    }

    extern "RustQt" {
        #[cxx_override]
        fn data(self: &FolderModel, index: &QModelIndex, role: i32) -> QVariant;
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &FolderModel) -> QHash_i32_QByteArray;
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &FolderModel, parent: &QModelIndex) -> i32;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(bool, light, READ, NOTIFY = theme_changed)]
        #[qproperty(QString, accent, READ, NOTIFY = theme_changed)]
        // Counts the changes of the settings files (fili-file.toml, theme.toml): bindings that read it, and the
        // headless header (Main.qml, onThemeChanged), follow a change made while the window is open
        #[qproperty(i32, settings_rev, cxx_name = "settingsRev", READ, NOTIFY = theme_changed)]
        #[qproperty(bool, key_nav, cxx_name = "keyNav")]
        type Fili = super::FiliRust;

        #[qsignal]
        #[cxx_name = "themeChanged"]
        fn theme_changed(self: Pin<&mut Fili>);

        // Volumes or mounts changed: the sidebar reads its places again
        #[qsignal]
        #[cxx_name = "placesChanged"]
        fn places_changed(self: Pin<&mut Fili>);
        // Resident mode: this process is a loaded spare (window hidden) until a launch claims it, which emits claimed
        #[qinvokable]
        #[cxx_name = "isSpare"]
        fn is_spare(self: &Fili) -> bool;
        #[qsignal]
        fn claimed(self: Pin<&mut Fili>);
        // Command from the assistant (fili-file ctl): number (to give back to reply), verb, argument, body
        #[qsignal]
        fn command(self: Pin<&mut Fili>, id: i32, verb: &QString, arg: &QString, body: &QString);
        // Volume mounted at the request of mount_volume (path) or error (text)
        #[qsignal]
        fn mounted(self: Pin<&mut Fili>, path: &QString);
        #[qsignal]
        #[cxx_name = "volumeError"]
        fn volume_error(self: Pin<&mut Fili>, message: &QString);
        // Merged theme (kit reader: theme in use + theme.toml + ~/.config/filigrane/fili-file.toml), as JSON: see config::theme_json
        #[qinvokable]
        #[cxx_name = "themeJson"]
        fn theme_json(self: &Fili) -> QString;
        // File picker mode (FileChooser portal): "" outside this mode, else "open" or "save"
        #[qinvokable]
        #[cxx_name = "pickKind"]
        fn pick_kind(self: &Fili) -> QString;
        // Whether an optional program (fili-archive, fili-share) is installed
        #[qinvokable]
        #[cxx_name = "hasTool"]
        fn has_tool(self: &Fili, name: &QString) -> bool;
        // Window management under niri (the window panel of the toolbar)
        #[qinvokable]
        #[cxx_name = "windowControl"]
        fn window_control(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "windowState"]
        fn window_state(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "header"]
        fn header(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "footer"]
        fn footer(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "windowButtons"]
        fn window_buttons(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "setWindowButtons"]
        fn set_window_buttons(self: &Fili, on: bool);
        #[qinvokable]
        #[cxx_name = "windowAction"]
        fn window_action(self: &Fili, name: &QString) -> bool;
        #[qinvokable]
        #[cxx_name = "pickTitle"]
        fn pick_title(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "pickName"]
        fn pick_name(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "pickAccept"]
        fn pick_accept(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "pickMultiple"]
        fn pick_multiple(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "pickDirectory"]
        fn pick_directory(self: &Fili) -> bool;
        // Names of the filters, as JSON: ["Images", "All files"]
        #[qinvokable]
        #[cxx_name = "pickFilters"]
        fn pick_filters(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "pickFilter"]
        fn pick_filter(self: &Fili) -> i32;
        // Writes the selection (one path per line) and quits; pickCancel quits without writing anything
        #[qinvokable]
        #[cxx_name = "pickFinish"]
        fn pick_finish(self: &Fili, paths: &QString, filter: i32);
        // Columns shown in the list (keys separated by commas), kept in the user's state
        #[qinvokable]
        fn columns(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "setColumns"]
        fn set_columns(self: &Fili, keys: &QString);
        // View of the file list: "list" or "grid", kept in the user's state
        #[qinvokable]
        #[cxx_name = "viewMode"]
        fn view_mode(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "setViewMode"]
        fn set_view_mode(self: &Fili, mode: &QString);
        // Small interface state kept between two launches (widths of the columns "col.size", of the preview panel
        // "preview"): value as text, empty when absent
        #[qinvokable]
        #[cxx_name = "uiState"]
        fn ui_state(self: &Fili, key: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "setUiState"]
        fn set_ui_state(self: &Fili, key: &QString, value: &QString);
        #[qinvokable]
        #[cxx_name = "previewShown"]
        fn preview_shown(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "setPreviewShown"]
        fn set_preview_shown(self: &Fili, on: bool);
        // Folder of the items of the Trash (the "Trash" place of the sidebar)
        #[qinvokable]
        #[cxx_name = "trashPath"]
        fn trash_path(self: &Fili) -> QString;
        // New Casier window on this folder (detached tab)
        #[qinvokable]
        #[cxx_name = "openWindow"]
        fn open_window(self: &Fili, path: &QString);
        // Removes a folder from the "Recents" section of the sidebar
        #[qinvokable]
        #[cxx_name = "forgetVisit"]
        fn forget_visit(self: Pin<&mut Fili>, path: &QString);
        #[qinvokable]
        #[cxx_name = "pathExists"]
        fn path_exists(self: &Fili, path: &QString) -> bool;
        // Preview of a file: first line = kind (image, pdf, text, folder, none), rest = text or path of the image
        #[qinvokable]
        #[cxx_name = "previewInfo"]
        fn preview_info(self: &Fili, path: &QString) -> QString;
        // Content of the Quick Look overlay (pictures, videos and sounds are shown by the overlay itself): first line =
        // kind (text, pdf, folder, other, none), rest = text, listing, or the facts of a file that cannot be shown
        #[qinvokable]
        #[cxx_name = "quickLookContent"]
        fn quick_look_content(self: &Fili, path: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "pickCancel"]
        fn pick_cancel(self: &Fili);
        // Favoris de l'utilisateur (signets GTK) et presse-papiers (wl-copy)
        #[qinvokable]
        #[cxx_name = "addFavorite"]
        fn add_favorite(self: Pin<&mut Fili>, path: &QString);
        #[qinvokable]
        #[cxx_name = "removeFavorite"]
        fn remove_favorite(self: Pin<&mut Fili>, path: &QString);
        // The icon the user chose for a folder (a favorite, a pinned tab): any FiliIcon of the kit, picked in FiliIconPicker;
        // setFolderIcon("" = back to its own icon) keeps the choice. folderIcon: the FiliIcon a folder shows (chosen or its own)
        #[qinvokable]
        #[cxx_name = "setFolderIcon"]
        fn set_folder_icon(self: Pin<&mut Fili>, path: &QString, icon: &QString);
        #[qinvokable]
        #[cxx_name = "folderIcon"]
        fn folder_icon(self: &Fili, path: &QString) -> QString;
        // The icon chosen for a folder, "" when none (the picker marks it)
        #[qinvokable]
        #[cxx_name = "chosenFolderIcon"]
        fn chosen_folder_icon(self: &Fili, path: &QString) -> QString;
        // Moves a favorite one step up (-1) or down (1) inside the Favorites section; true when it moved
        #[qinvokable]
        #[cxx_name = "moveFavorite"]
        fn move_favorite(self: Pin<&mut Fili>, path: &QString, delta: i32) -> bool;
        // Drops a favorite at a position of the Favorites section (0 = first), as a drag with the mouse does
        #[qinvokable]
        #[cxx_name = "moveFavoriteTo"]
        fn move_favorite_to(self: Pin<&mut Fili>, path: &QString, index: i32) -> bool;
        // The trash contains something (full or empty icon of the sidebar)
        #[qinvokable]
        #[cxx_name = "trashFull"]
        fn trash_full(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "isFavorite"]
        fn is_favorite(self: &Fili, path: &QString) -> bool;
        // Pinned tabs, kept for the next windows: their folders, one per line (state file `pinned-tabs`)
        #[qinvokable]
        #[cxx_name = "pinnedTabs"]
        fn pinned_tabs(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "setPinnedTabs"]
        fn set_pinned_tabs(self: &Fili, paths: &QString);
        #[qinvokable]
        #[cxx_name = "copyText"]
        fn copy_text(self: &Fili, text: &QString);
        // Debug panel (src/logs.rs): the log entries after number `since` as JSON {"seq": last number, "entries": [[level,
        // text], ...]} (level 0 debug, 1 info, 2 warning, 3 error), the file of the log, a way to empty the panel, the file
        // opened by its application, and "Ask Lia": records an incident and asks Lia to look at it (its id, "" on failure)
        #[qinvokable]
        fn logs(self: &Fili, since: i32) -> QString;
        #[qinvokable]
        #[cxx_name = "logFile"]
        fn log_file(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "clearLogs"]
        fn clear_logs(self: &Fili);
        #[qinvokable]
        #[cxx_name = "openPath"]
        fn open_path(self: &Fili, path: &QString);
        #[qinvokable]
        #[cxx_name = "reportProblem"]
        fn report_problem(self: &Fili, text: &QString) -> QString;
        // "Ask Lia" button of the header: opens the chat session scoped to this application (`fili-ai here`)
        #[qinvokable]
        #[cxx_name = "askLia"]
        fn ask_lia(self: &Fili);
        // Path suggestions for what the user types in the path field (JSON: [{name, path, dir}])
        #[qinvokable]
        #[cxx_name = "pathSuggest"]
        fn path_suggest(self: &Fili, text: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "mountVolume"]
        fn mount_volume(self: Pin<&mut Fili>, dev: &QString);
        #[qinvokable]
        #[cxx_name = "unmountVolume"]
        fn unmount_volume(self: Pin<&mut Fili>, dev: &QString);
        // Sharing (fili-share): protocols and peers as JSON through shareProtocolsReady / sharePeersReady (separate thread, the
        // LocalSend search takes 2 s); shareSend sends the files (one path per line) as a detached task
        #[qinvokable]
        #[cxx_name = "shareProtocols"]
        fn share_protocols(self: Pin<&mut Fili>);
        #[qsignal]
        #[cxx_name = "shareProtocolsReady"]
        fn share_protocols_ready(self: Pin<&mut Fili>, json: &QString);
        #[qinvokable]
        #[cxx_name = "sharePeers"]
        fn share_peers(self: Pin<&mut Fili>, proto: &QString, tag: &QString);
        #[qsignal]
        #[cxx_name = "sharePeersReady"]
        fn share_peers_ready(self: Pin<&mut Fili>, proto: &QString, tag: &QString, json: &QString);
        #[qinvokable]
        #[cxx_name = "shareSend"]
        fn share_send(self: &Fili, proto: &QString, id: &QString, name: &QString, paths: &QString);
        // Files (one path per line) as one job in the Print panel (fili-print): how many were handed over (folders are skipped)
        #[qinvokable]
        #[cxx_name = "printFiles"]
        fn print_files(self: &Fili, paths: &QString) -> i32;
        // Choose the files to send to this device (fili-share send opens Casier's picker)
        #[qinvokable]
        #[cxx_name = "sharePick"]
        fn share_pick(self: &Fili, proto: &QString, id: &QString, name: &QString);
        // Reception (fili-share receive-info / received): state of the protocols and received files as JSON through
        // receiveInfoReady(info, received); receiveSet turns a protocol on or off then returns the state
        #[qinvokable]
        #[cxx_name = "receiveInfo"]
        fn receive_info(self: Pin<&mut Fili>);
        #[qsignal]
        #[cxx_name = "receiveInfoReady"]
        fn receive_info_ready(self: Pin<&mut Fili>, info: &QString, received: &QString);
        #[qinvokable]
        #[cxx_name = "receiveSet"]
        fn receive_set(self: Pin<&mut Fili>, proto: &QString, on: bool);
        // Network drive (gvfs): address smb://, sftp://, davs://, ftp://, nfs://; answer through mounted / volumeError
        #[qinvokable]
        #[cxx_name = "connectServer"]
        fn connect_server(
            self: Pin<&mut Fili>,
            uri: &QString,
            user: &QString,
            password: &QString,
            remember: bool,
        );
        // The password of a server is unknown or was refused: Connect to Server opens with this address
        #[qsignal]
        #[cxx_name = "credentialsNeeded"]
        fn credentials_needed(self: Pin<&mut Fili>, uri: &QString);
        // The shares of a server (smb://user@host/), one name per line, through sharesListed
        #[qinvokable]
        #[cxx_name = "listShares"]
        fn list_shares(self: Pin<&mut Fili>, uri: &QString, name: &QString);
        #[qsignal]
        #[cxx_name = "sharesListed"]
        fn shares_listed(self: Pin<&mut Fili>, base: &QString, name: &QString, names: &QString);
        // A folder of a network share that is not mounted any more (favorite, recent): true when it is being reconnected,
        // then reconnected(path) says it can be opened
        #[qinvokable]
        fn reconnect(self: Pin<&mut Fili>, path: &QString) -> bool;
        #[qsignal]
        fn reconnected(self: Pin<&mut Fili>, path: &QString);
        #[qinvokable]
        fn tr(self: &Fili, text: &QString) -> QString;
        // Name of a folder for the user (a network share is "share on Server", not its technical folder name), and the
        // gvfs mount folder that contains a path ("" for a local path)
        #[qinvokable]
        #[cxx_name = "nameOf"]
        fn name_of(self: &Fili, path: &QString) -> QString;
        #[qinvokable]
        #[cxx_name = "mountRoot"]
        fn mount_root(self: &Fili, path: &QString) -> QString;
        // Folder icon in the accent color (other icons unchanged)
        #[qinvokable]
        fn tint(self: &Fili, url: &QString, accent: &QString, light: bool) -> QString;
        // About Casier card: rows [[label, value]] as JSON, and the folder of the default theme (light or dark)
        #[qinvokable]
        #[cxx_name = "aboutRows"]
        fn about_rows(self: &Fili) -> QString;
        #[qinvokable]
        #[cxx_name = "aboutFolder"]
        fn about_folder(self: &Fili, light: bool) -> QString;
        #[qinvokable]
        #[cxx_name = "aboutLogo"]
        fn about_logo(self: &Fili, light: bool) -> QString;
        // Places of the sidebar, as JSON: [{section, name, path, icon}]
        #[qinvokable]
        fn places(self: &Fili, color: &QString, bright: &QString) -> QString;
        // Content of a folder for a column of the column view, as JSON: [{name, path, isDir, icon, hidden}] (sorted like the
        // folder shown; 4000 entries at most; "[]" when it cannot be read)
        #[qinvokable]
        #[cxx_name = "listFolder"]
        fn list_folder(
            self: &Fili,
            path: &QString,
            show_hidden: bool,
            sort_key: i32,
            sort_desc: bool,
        ) -> QString;
        // First command-line argument (folder, file or file:// URL), else the home folder
        #[qinvokable]
        #[cxx_name = "startPath"]
        fn start_path(self: &Fili) -> QString;
        #[qinvokable]
        fn home(self: &Fili) -> QString;
        // Started with --info (FileManager1.ShowItemProperties): the information window opens at startup
        // Started without a folder (launcher, New Window): the pinned tabs come back
        #[qinvokable]
        #[cxx_name = "startPlain"]
        fn start_plain(self: &Fili) -> bool;
        #[qinvokable]
        #[cxx_name = "startInfo"]
        fn start_info(self: &Fili) -> bool;
        // Context for the assistant (fili-context): folder shown and selection (paths separated by line breaks);
        // an empty folder removes the context (closing)
        // Answer (a JSON line) to the command `id` of ctl
        #[qinvokable]
        fn reply(self: &Fili, id: i32, text: &QString);
        #[qinvokable]
        fn pid(self: &Fili) -> i32;
        #[qinvokable]
        #[cxx_name = "publishContext"]
        fn publish_context(
            self: &Fili,
            location: &QString,
            selection: &QString,
            results: &QString,
            disabled: &QString,
        );
    }

    // Disk Usage (View > Disk Usage…): a folder scanned in the background, its levels laid out as a treemap (usage.rs)
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, root, READ, NOTIFY = usage_changed)]
        #[qproperty(bool, scanning, READ, NOTIFY = usage_changed)]
        // While scanning: files and bytes seen so far; then the total, and what can be regenerated
        #[qproperty(i32, files, READ, NOTIFY = usage_changed)]
        #[qproperty(QString, bytes, READ, NOTIFY = usage_changed)]
        #[qproperty(QString, regenerable, READ, NOTIFY = usage_changed)]
        // Counts the changes of the tree (new scan, item moved to the trash): the views read their level again
        #[qproperty(i32, rev, READ, NOTIFY = usage_changed)]
        type DiskUsage = super::DiskUsageRust;

        #[qsignal]
        #[cxx_name = "usageChanged"]
        fn usage_changed(self: Pin<&mut DiskUsage>);
        #[qinvokable]
        fn scan(self: Pin<&mut DiskUsage>, path: &QString);
        #[qinvokable]
        fn cancel(self: Pin<&mut DiskUsage>);
        // Items of the level rel (relative to the root, "" = the root) laid out in w x h, as JSON (usage::level_json)
        #[qinvokable]
        fn level(self: &DiskUsage, rel: &QString, w: f64, h: f64) -> QString;
        // One item: {name, size, sizeText, files, dir, regen, kind}, or {} when unknown
        #[qinvokable]
        fn item(self: &DiskUsage, rel: &QString) -> QString;
        // The item was moved to the trash: taken off the tree and the totals
        #[qinvokable]
        fn forget(self: Pin<&mut DiskUsage>, rel: &QString);
    }

    impl cxx_qt::Initialize for Fili {}
    impl cxx_qt::Threading for Fili {}
    impl cxx_qt::Threading for DiskUsage {}
    impl cxx_qt::Initialize for FolderModel {}
    impl cxx_qt::Threading for FolderModel {}
}

use crate::query::Query;
use crate::{apps, discover, fs, i18n, icons, ops, pick, scrub, visits, volumes, watch::Watcher};
use core::pin::Pin;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QByteArray, QHash, QHashPair_i32_QByteArray, QModelIndex, QString, QVariant};
use qobject::{Fili, FolderModel};
use std::fmt::Write as _;
use std::{
    collections::HashSet,
    env,
    os::unix::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const ROLE_NAME: i32 = 256;
const ROLE_PATH: i32 = 257;
const ROLE_DIR: i32 = 258;
const ROLE_SIZE: i32 = 259;
const ROLE_DATE: i32 = 260;
const ROLE_ICON: i32 = 261;
const ROLE_HIDDEN: i32 = 262;
const ROLE_THUMB: i32 = 263;
const ROLE_THUMB_READY: i32 = 264;
const ROLE_IMAGE: i32 = 265;
const ROLE_KIND: i32 = 266;
const ROLE_CREATED: i32 = 267;
const ROLE_PERMS: i32 = 268;
const ROLE_OWNER: i32 = 269;
const ROLE_VIDEO: i32 = 270;

fn home() -> String {
    env::var("HOME").unwrap_or_else(|_| "/".into())
}

// XDG personal folders (user-dirs.dirs, else ~/Desktop, ~/Documents...) -> freedesktop icon name
fn xdg_dirs() -> Vec<(String, &'static str)> {
    let home = home();
    let config = env::var("XDG_CONFIG_HOME").unwrap_or_else(|_| format!("{home}/.config"));
    let text = std::fs::read_to_string(format!("{config}/user-dirs.dirs")).unwrap_or_default();
    let dirs = [
        ("XDG_DESKTOP_DIR", "Desktop", "user-desktop"),
        ("XDG_DOCUMENTS_DIR", "Documents", "folder-documents"),
        ("XDG_DOWNLOAD_DIR", "Downloads", "folder-download"),
        ("XDG_MUSIC_DIR", "Music", "folder-music"),
        ("XDG_PICTURES_DIR", "Pictures", "folder-pictures"),
        ("XDG_VIDEOS_DIR", "Videos", "folder-videos"),
    ];
    let mut out = Vec::new();
    for (key, fallback, icon) in dirs {
        let v = text
            .lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
            .map(|v| v.trim().trim_matches('"'));
        let p = v.map_or_else(
            || format!("{home}/{fallback}"),
            |v| v.replace("$HOME", &home),
        );
        if p != home && Path::new(&p).is_dir() {
            out.push((p, icon));
        }
    }
    out
}

// Default favorites, in the Finder's order: Applications, Desktop, Documents, Downloads, home folder,
// then Pictures, Music, Videos. (path, icon name)
fn default_favorites() -> Vec<(String, &'static str)> {
    let home = home();
    let xdg = xdg_dirs();
    let by_icon = |icon: &str| xdg.iter().find(|(_, i)| *i == icon).cloned();
    let mut out = Vec::new();
    let apps = format!("{home}/Applications");
    if Path::new(&apps).is_dir() {
        out.push((apps, "folder-applications"));
    }
    for icon in ["user-desktop", "folder-documents", "folder-download"] {
        out.extend(by_icon(icon));
    }
    out.push((home.clone(), "user-home"));
    for icon in ["folder-pictures", "folder-music", "folder-videos"] {
        out.extend(by_icon(icon));
    }
    out
}

fn bookmarks_file() -> PathBuf {
    let config = env::var("XDG_CONFIG_HOME").unwrap_or_else(|_| format!("{}/.config", home()));
    PathBuf::from(config).join("gtk-3.0/bookmarks")
}

// Favorites of the user: GTK bookmarks (shared with the file chooser), "file:///path label"
fn bookmarks() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(bookmarks_file()).unwrap_or_default();
    text.lines()
        .filter_map(|line| {
            let (uri, label) = line.split_once(' ').unwrap_or((line, ""));
            Some((
                percent_decode(uri.strip_prefix("file://")?),
                label.to_string(),
            ))
        })
        .collect()
}

fn write_bookmarks(list: &[(String, String)]) -> std::io::Result<()> {
    let file = bookmarks_file();
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut text = String::new();
    for (p, label) in list {
        let _ = writeln!(
            text,
            "file://{}{}{}",
            ops::encode(p),
            if label.is_empty() { "" } else { " " },
            label
        );
    }
    std::fs::write(file, text)
}

// Order the user gave to the Favorites section: paths, one per line. Usage state, not configuration; the GTK bookmarks
// file is shared with other programs and keeps its own order
fn favorites_order_file() -> PathBuf {
    crate::state::file("favorites")
}

// Icons a favorite could take before any FiliIcon could be chosen (icon theme names): a choice saved then still shows
const FAVORITE_ICONS: [&str; 14] = [
    "folder",
    "user-home",
    "user-desktop",
    "folder-documents",
    "folder-download",
    "folder-pictures",
    "folder-music",
    "folder-videos",
    "folder-publicshare",
    "folder-templates",
    "folder-remote",
    "folder-cloud",
    "user-bookmarks",
    "network-workgroup",
];

// The icon the user chose for a favorite (path, then icon name per line, tab-separated)
fn favorite_icon_file() -> PathBuf {
    crate::state::file("favorite-icons")
}

// The FiliIcon (kit line icon) closest to an icon theme name of a place: a folder without a chosen icon shows it in a tab
fn kit_icon_of(theme: &str) -> &'static str {
    match theme {
        "user-home" => "user",
        "user-desktop" | "computer" => "monitor",
        "folder-documents" => "file-text",
        "folder-download" => "download",
        "folder-pictures" => "image",
        "folder-music" => "headphones",
        "folder-videos" => "video",
        "folder-publicshare" => "share",
        "folder-templates" => "file-plus",
        "folder-remote" | "network-server" => "server",
        "folder-cloud" => "globe",
        "user-bookmarks" => "star",
        "network-workgroup" => "network",
        "user-trash" | "user-trash-full" => "trash",
        "folder-applications" => "grid",
        "drive-harddisk" | "drive-removable-media" => "hard-drive",
        _ => "folder",
    }
}

// A name that can be a FiliIcon ("folder-plus"): the kit checks it exists, a wrong one shows nothing and falls back
fn is_icon_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 40
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

// The FiliIcon chosen for `path` in `choices`: a kit name as it is, an older theme name as its kit icon
fn chosen_kit_icon(path: &str, choices: &[(String, String)]) -> Option<String> {
    let (_, icon) = choices.iter().find(|(p, _)| p == path)?;
    if FAVORITE_ICONS.contains(&icon.as_str()) {
        Some(kit_icon_of(icon).to_string())
    } else if is_icon_name(icon) {
        Some(icon.clone())
    } else {
        None
    }
}

// The FiliIcon chosen for a sidebar row, "" when none or an older theme name (that one is drawn from the theme)
fn sidebar_kit_icon(path: &str, choices: &[(String, String)]) -> String {
    match choices.iter().find(|(p, _)| p == path) {
        Some((_, i)) if !FAVORITE_ICONS.contains(&i.as_str()) && is_icon_name(i) => i.clone(),
        _ => String::new(),
    }
}

fn favorite_icon_choices() -> Vec<(String, String)> {
    std::fs::read_to_string(favorite_icon_file())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(p, i)| (p.to_string(), i.to_string()))
        .collect()
}

// Paths sorted by the saved order; the ones it does not know (new favorites) keep their order, after the known ones
fn order_by_saved<T>(items: &mut [T], path_of: impl Fn(&T) -> &str, saved: &[String]) {
    items.sort_by_key(|i| {
        saved
            .iter()
            .position(|s| s == path_of(i))
            .unwrap_or(usize::MAX)
    });
}

// Moves `path` one step (delta -1 up, 1 down) inside `paths`; false when it is absent or already at that end
fn shift_path(paths: &mut [String], path: &str, delta: i32) -> bool {
    let Some(i) = paths.iter().position(|p| p == path) else {
        return false;
    };
    let j = if delta < 0 {
        i.checked_sub(1)
    } else {
        i.checked_add(usize::from(delta > 0))
    };
    let Some(j) = j.filter(|&j| j < paths.len()) else {
        return false;
    };
    paths.swap(i, j);
    true
}

// Puts `path` at `index` (clamped) in `paths`; false when it is absent or already there
fn place_path(paths: &mut Vec<String>, path: &str, index: i32) -> bool {
    let Some(i) = paths.iter().position(|p| p == path) else {
        return false;
    };
    let j = usize::try_from(index).unwrap_or(0).min(paths.len() - 1);
    if i == j {
        return false;
    }
    let p = paths.remove(i);
    paths.insert(j, p);
    true
}

// (label, path, icon name, added by the user) of the Favorites section, in the user's order: the defaults of the Finder
// (Applications, Desktop, Documents, Downloads, home, Pictures, Music, Videos), then the GTK bookmarks
fn favorite_items() -> Vec<(String, String, &'static str, bool)> {
    let mut out: Vec<(String, String, &'static str, bool)> = Vec::new();
    for (p, icon) in default_favorites() {
        out.push((volumes::display_name(&p), p, icon, false));
    }
    for (p, label) in bookmarks() {
        // A folder of a network share stays a favorite while the share is not mounted: a click reconnects it
        if out.iter().any(|(_, o, _, _)| *o == p)
            || (!Path::new(&p).is_dir() && volumes::unmounted_share_uri(&p).is_none())
        {
            continue;
        }
        let label = if label.is_empty() {
            volumes::display_name(&p)
        } else {
            label
        };
        let icon = if label.to_lowercase().contains("icloud") {
            "folder-cloud"
        } else {
            "folder"
        };
        out.push((label, p, icon, true));
    }
    let chosen = favorite_icon_choices();
    for item in &mut out {
        if let Some(icon) = chosen
            .iter()
            .find(|(p, _)| *p == item.1)
            .and_then(|(_, i)| FAVORITE_ICONS.iter().find(|n| *n == i))
        {
            item.2 = icon;
        }
    }
    let saved: Vec<String> = std::fs::read_to_string(favorites_order_file())
        .unwrap_or_default()
        .lines()
        .map(String::from)
        .collect();
    order_by_saved(&mut out, |i| &i.1, &saved);
    out
}

use ops::decode as percent_decode;

// Cleaned absolute path (~, file://, ., ..), without following links: the path shown stays the one walked
fn normalize(p: &str, base: &str) -> PathBuf {
    let p = p.trim();
    let p = match p.strip_prefix("file://") {
        Some(rest) => percent_decode(rest),
        None => p.to_string(),
    };
    let p = if p == "~" {
        home()
    } else if let Some(rest) = p.strip_prefix("~/") {
        format!("{}/{rest}", home())
    } else {
        p
    };
    let full = if p.starts_with('/') {
        PathBuf::from(p)
    } else {
        Path::new(base).join(p)
    };
    let mut out = PathBuf::from("/");
    for c in full.components() {
        match c {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::Normal(n) => out.push(n),
            _ => {}
        }
    }
    out
}

fn json(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", u32::from(c));
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

// Starts a detached program (does not die with fili-file), reaped by a thread so that no zombie is left
fn spawn(program: &str, arg: &str, dir: &Path) {
    spawn_detached(Command::new(program).arg(arg).current_dir(dir));
}

// Starts a detached command (own process group, closed streams) and has a thread reap it. A failure to
// start (program missing) is written to the standard error of fili-file instead of being lost.
fn spawn_detached(cmd: &mut Command) {
    let child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn();
    match child {
        Ok(mut child) => {
            std::thread::spawn(move || child.wait());
        }
        Err(e) => eprintln!(
            "fili-file: cannot run {}: {e}",
            cmd.get_program().to_string_lossy()
        ),
    }
}

// Thumbnails already seen on disk: data() is called each time a row is drawn, one stat per call would be wasted
static THUMBS_SEEN: std::sync::Mutex<Option<HashSet<PathBuf>>> = std::sync::Mutex::new(None);

fn thumb_known(t: &Path) -> bool {
    let mut g = THUMBS_SEEN
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let seen = g.get_or_insert_with(HashSet::new);
    if seen.contains(t) {
        return true;
    }
    let ok = t.exists();
    if ok {
        seen.insert(t.to_path_buf());
    }
    ok
}

fn thumb_exists(e: &fs::Entry) -> bool {
    thumb_known(&thumb_path(e))
}

// Thumbnail of a PDF (first page by pdftoppm) or of a video (its first picture), kept in ~/.cache/filigrane/thumbs (name = path, date, size)
fn thumb_path(e: &fs::Entry) -> PathBuf {
    use std::hash::{Hash, Hasher};
    if icons::is_video(e) {
        return scrub::dir(&cache_home(), &e.path, e.mtime, e.size).join("0.jpg");
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (&e.path, e.mtime, e.size).hash(&mut h);
    let cache = env::var("XDG_CACHE_HOME").unwrap_or_else(|_| format!("{}/.cache", home()));
    PathBuf::from(cache).join(format!("filigrane/thumbs/{:016x}.png", h.finish()))
}

fn cache_home() -> PathBuf {
    PathBuf::from(env::var("XDG_CACHE_HOME").unwrap_or_else(|_| format!("{}/.cache", home())))
}

// Preview of the side panel: "kind\ncontent". Text: 6 KiB at most, only UTF-8 without a null byte.
// PDF: first page at 480 px by pdftoppm, kept in the thumbnail cache.
fn preview(path: &str) -> String {
    use std::io::Read;
    let p = Path::new(path);
    let Ok(meta) = std::fs::metadata(p) else {
        return "none\n".into();
    };
    if meta.is_dir() {
        let Ok(rd) = std::fs::read_dir(p) else {
            return "none\n".into();
        };
        let mut names: Vec<(bool, String)> = rd
            .flatten()
            .map(|e| {
                (
                    e.path().is_dir(),
                    e.file_name().to_string_lossy().into_owned(),
                )
            })
            .filter(|(_, n)| !n.starts_with('.'))
            .collect();
        let total = names.len();
        names.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
        });
        let mut out = String::from("folder\n");
        for (d, n) in names.iter().take(30) {
            out.push_str(n);
            if *d {
                out.push('/');
            }
            out.push('\n');
        }
        if total > 30 {
            let _ = writeln!(out, "… {}", total - 30);
        }
        return out;
    }
    let name = path.rsplit('/').next().unwrap_or("");
    if icons::is_image_name(name) {
        return if meta.len() < 20 << 20 {
            format!("image\nfile://{path}")
        } else {
            "none\n".into()
        };
    }
    if name.to_lowercase().ends_with(".pdf") {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (path, meta.len(), meta.modified().ok(), "preview").hash(&mut h);
        let cache = env::var("XDG_CACHE_HOME").unwrap_or_else(|_| format!("{}/.cache", home()));
        let stem = PathBuf::from(cache).join(format!("filigrane/thumbs/{:016x}", h.finish()));
        let png = stem.with_extension("png");
        if !png.exists() {
            if let Some(dir) = png.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = Command::new("pdftoppm")
                .args([
                    "-png",
                    "-f",
                    "1",
                    "-l",
                    "1",
                    "-scale-to",
                    "480",
                    "-singlefile",
                    path,
                ])
                .arg(&stem)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        return if png.exists() {
            format!("image\nfile://{}", png.display())
        } else {
            "none\n".into()
        };
    }
    let mut buf = Vec::new();
    if std::fs::File::open(p)
        .and_then(|f| f.take(6144).read_to_end(&mut buf))
        .is_err()
        || buf.contains(&0)
    {
        return "none\n".into();
    }
    let text = match String::from_utf8(buf) {
        Ok(t) => t,
        Err(e) => {
            // Cut in the middle of a character at the end: the valid beginning is kept
            let n = e.utf8_error().valid_up_to();
            if e.utf8_error().error_len().is_some() || n + 4 < e.as_bytes().len() {
                return "none\n".into();
            }
            String::from_utf8_lossy(&e.as_bytes()[..n]).into_owned()
        }
    };
    format!("text\n{text}")
}

// Content of the Quick Look overlay: see `quickLookContent`. Text: 512 KiB at most. Folder: 500 entries at most, hidden ones left out.
fn quick_look(path: &str) -> String {
    use std::io::Read;
    let p = Path::new(path);
    let Ok(meta) = std::fs::metadata(p) else {
        return "none\n".into();
    };
    if meta.is_dir() {
        let Ok(rd) = std::fs::read_dir(p) else {
            return "none\n".into();
        };
        let mut names: Vec<(bool, String)> = rd
            .flatten()
            .map(|e| {
                (
                    e.path().is_dir(),
                    e.file_name().to_string_lossy().into_owned(),
                )
            })
            .filter(|(_, n)| !n.starts_with('.'))
            .collect();
        let total = names.len();
        names.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
        });
        let mut out = String::from("folder\n");
        for (d, n) in names.iter().take(500) {
            out.push_str(n);
            if *d {
                out.push('/');
            }
            out.push('\n');
        }
        if total > 500 {
            let _ = writeln!(out, "… {}", total - 500);
        }
        return out;
    }
    // PDF: read by the overlay itself (QtPdf, selectable text)
    if path.to_lowercase().ends_with(".pdf") {
        return "pdf\n".into();
    }
    let mut buf = Vec::new();
    if std::fs::File::open(p)
        .and_then(|f| f.take(512 << 10).read_to_end(&mut buf))
        .is_ok()
        && !buf.contains(&0)
    {
        let cut = meta.len() > buf.len() as u64;
        let text = match String::from_utf8(buf) {
            Ok(t) => Some(t),
            Err(e) => {
                // Cut in the middle of a character at the end: the valid beginning is kept
                let n = e.utf8_error().valid_up_to();
                if e.utf8_error().error_len().is_none() && n + 4 >= e.as_bytes().len() {
                    Some(String::from_utf8_lossy(&e.as_bytes()[..n]).into_owned())
                } else {
                    None
                }
            }
        };
        if let Some(t) = text {
            return format!("text\n{t}{}", if cut { "\n…" } else { "" });
        }
    }
    // Cannot be shown: the facts of the file
    let mime = Command::new("file")
        .args(["-b", "--mime-type", "--"])
        .arg(path)
        .stdin(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    format!("other\n{}\n{}", meta.len(), mime)
}

// What every folder view of the process shares (the panes of a window, the windows): Ctrl+Z undoes the last operation
// wherever it was made, and a cut in one pane is a move when pasted in another
struct Shared {
    undo: Vec<Undo>,
    clipboard: Vec<String>,
    clip_cut: bool,
}
static SHARED: std::sync::Mutex<Shared> = std::sync::Mutex::new(Shared {
    undo: Vec::new(),
    clipboard: Vec::new(),
    clip_cut: false,
});
fn shared() -> std::sync::MutexGuard<'static, Shared> {
    SHARED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

// Name without the extension of a recognized archive (None: it is not an archive)
fn archive_stem(name: &str) -> Option<String> {
    let lower = name.to_lowercase();
    for ext in [
        ".tar.gz", ".tar.xz", ".tar.bz2", ".tar.zst", ".tgz", ".tar", ".zip", ".7z", ".rar", ".iso",
    ] {
        if lower.ends_with(ext) && name.len() > ext.len() {
            return Some(name[..name.len() - ext.len()].to_string());
        }
    }
    None
}

// Output of `fili-share ARGS` (JSON); empty list if the script is missing or fails
fn share_run(args: &[&str]) -> String {
    match Command::new(bin("fili-share"))
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    {
        Ok(o) if !o.stdout.is_empty() => String::from_utf8_lossy(&o.stdout).into_owned(),
        _ => "[]".into(),
    }
}

// The program that compresses and extracts: the optional fili-archive tool when installed, otherwise Casier itself
// (`fili-file archive ...`, same arguments and output, see archive.rs)
fn archive_command() -> Command {
    if crate::tools::available("fili-archive") {
        return Command::new(bin("fili-archive"));
    }
    let mut c = Command::new(std::env::current_exe().unwrap_or_else(|_| "fili-file".into()));
    c.arg("archive");
    c
}

// Program to run: its full path when found (PATH, then ~/.local/bin), else the bare name
// Whether a connection error means the credentials are missing or wrong (so the user is asked), not a broken network
fn auth_refused(error: &str) -> bool {
    [
        "password",
        "Invalid argument",
        "Permission denied",
        "Access denied",
        "denied",
    ]
    .iter()
    .any(|k| error.contains(k))
}

fn bin(name: &str) -> String {
    crate::tools::find(name).map_or_else(|| name.to_string(), |p| p.to_string_lossy().into_owned())
}

// independent view flags (hidden files, folders first, ...) read by QML properties
#[allow(clippy::struct_excessive_bools)]
#[derive(Default)]
pub struct FolderModelRust {
    path: QString,
    show_hidden: bool,
    sort_key: i32,
    sort_desc: bool,
    can_back: bool,
    can_forward: bool,
    status: QString,
    error: QString,
    filter: QString,
    results: QString,
    shown: QString,
    // File chooser filter (index in pick::Pick::filters, -1: none)
    pick_filter: i32,
    busy: bool,
    progress: f64,
    job: QString,
    in_trash: bool,
    can_paste: bool,
    can_undo: bool,
    dir: String,
    all: Vec<fs::Entry>,
    // The whole content of the folder at every level (fuzzy search), built on the first keystroke
    index: Option<Vec<fs::Entry>>,
    // The index carries sizes and dates
    index_metadata: bool,
    indexing: bool,
    // Search results in use (see hold), and when the next batch of the index may refresh them
    held: bool,
    next_refresh: Option<Instant>,
    rows: Vec<fs::Entry>,
    history_back: Vec<String>,
    history_forward: Vec<String>,
    now: i64,
    // Thumbnails being made, folder being read again by inotify / to read again (see live_reload), and the number of
    // the index being built (any change cancels it): one of each per view
    thumbing: Arc<AtomicBool>,
    scrub_gen: Arc<AtomicU64>,
    reloading: Arc<AtomicBool>,
    reload_again: Arc<AtomicBool>,
    index_gen: Arc<AtomicU64>,
    cancel: Arc<AtomicBool>,
    watcher: Option<Watcher>,
    column_watcher: Option<Watcher>,
    // Copy or move waiting for the answer to `conflict`
    pending: Option<(Vec<String>, String, Mode)>,
    // Copies and moves waiting for the operation in progress to end (queue, in order)
    queue: Vec<(Vec<String>, String, Mode, Policy)>,
}

// What Ctrl+Z undoes (the most recent last, 20 at most)
enum Undo {
    // (ancien chemin, nouveau chemin)
    Rename(PathBuf, PathBuf),
    Trash(Vec<ops::Trashed>),
    // Items created (copies, new folder, items put back): undoing = putting them in the trash
    Created(Vec<PathBuf>),
    // (origine, destination)
    Moved(Vec<(PathBuf, PathBuf)>),
    // (chemin, anciens droits)
    Mode(PathBuf, u32),
    // Bulk rename: (old path, new path)
    Renames(Vec<(PathBuf, PathBuf)>),
}

// What to do with a name already taken in the destination
#[derive(Clone, Copy, PartialEq)]
enum Policy {
    Both,
    Replace,
    Skip,
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Copy,
    Move,
    // Move on the same volume, copy otherwise (drag and drop)
    Auto,
}

struct ArchiveOpts {
    name: String,
    format: String,
    level: String,
    skip_hidden: bool,
}

fn paths_of(list: &QString) -> Vec<String> {
    list.to_string()
        .split('\n')
        .filter(|p| !p.is_empty())
        .map(String::from)
        .collect()
}

// Wayland clipboard (wl-clipboard). Reads are short: wl-paste returns as soon as the selection has been read.
fn clip_set(paths: &[String]) {
    if paths.is_empty() {
        return;
    }
    let text = paths
        .iter()
        .map(|p| format!("file://{}", ops::encode(p)))
        .collect::<Vec<_>>()
        .join("\r\n");
    let child = Command::new("wl-copy")
        .args(["--type", "text/uri-list"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    if let Ok(mut child) = child {
        if let Some(mut stdin) = child.stdin.take() {
            use std::io::Write;
            let _ = stdin.write_all(text.as_bytes());
        }
        std::thread::spawn(move || child.wait());
    }
}

fn clip_clear() {
    let _ = Command::new("wl-copy")
        .arg("--clear")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

fn clip_read(mime: &str) -> Option<String> {
    let out = Command::new("wl-paste")
        .args(["--no-newline", "--type", mime])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    (out.status.success() && !out.stdout.is_empty())
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

fn clip_has_files() -> bool {
    let out = Command::new("wl-paste")
        .arg("--list-types")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    out.is_ok_and(|o| {
        let t = String::from_utf8_lossy(&o.stdout);
        t.lines()
            .any(|l| l == "text/uri-list" || l == "x-special/gnome-copied-files")
    })
}

// Files of the clipboard and "cut" if the source application says so (GNOME, Thunar: x-special/gnome-copied-files)
fn clip_get() -> Option<(Vec<String>, Option<bool>)> {
    let (text, gnome) = match clip_read("x-special/gnome-copied-files") {
        Some(t) => (t, true),
        None => (clip_read("text/uri-list")?, false),
    };
    let parsed = parse_clip(&text, gnome);
    (!parsed.0.is_empty()).then_some(parsed)
}

// gnome: first line "copy" or "cut", then one URI per line; otherwise one URI per line (# = comment)
fn parse_clip(text: &str, gnome: bool) -> (Vec<String>, Option<bool>) {
    let mut lines = text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'));
    let mut cut = None;
    let mut rest: Vec<&str> = lines.by_ref().collect();
    if gnome
        && let Some(&first) = rest.first()
        && !first.contains("://")
    {
        cut = Some(first == "cut");
        rest.remove(0);
    }
    let items = rest
        .iter()
        .filter(|l| l.starts_with("file://"))
        .map(|l| normalize(l, "/").to_string_lossy().into_owned())
        .collect();
    (items, cut)
}

fn job_label(items: &[String], mode: Mode) -> String {
    let what = if items.len() == 1 {
        base(&items[0])
    } else {
        fs::count(items.len())
    };
    if mode == Mode::Copy {
        i18n::trf("Copying %1", &[&what])
    } else {
        i18n::trf("Moving %1", &[&what])
    }
}

// Paths proposed for typed text: the folder is the part before the last "/" (~ and .. included), the rest is
// searched fzf-style in the names of this folder (hidden files only if the rest starts with a dot).
// Returns (name, full path, folder?): best scores first, folders before files with an equal score.
fn suggest(text: &str, limit: usize) -> Vec<(String, String, bool)> {
    let t = text.trim_start();
    // Without "/": already visited folders that match (like zoxide), then the content of the home folder
    let mut jumps: Vec<(String, String, bool)> = Vec::new();
    if !t.contains('/') && !t.is_empty() && !t.starts_with('~') {
        let mut scored: Vec<(i64, String)> = visits::ranked()
            .into_iter()
            .filter_map(|v| fs::fuzzy(&v.path, t).map(|s| (s, v.path)))
            .collect();
        scored.sort_by_key(|a| std::cmp::Reverse(a.0));
        jumps = scored
            .into_iter()
            .take(limit)
            .map(|(_, p)| (base(&p), p, true))
            .collect();
    }
    let (dir, needle) = match t.rfind('/') {
        Some(i) => (&t[..=i], &t[i + 1..]),
        None => ("~/", t),
    };
    let dir = normalize(dir, "/");
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut found: Vec<(i64, bool, String, String)> = Vec::new();
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') && !needle.starts_with('.') {
            continue;
        }
        let score = if needle.is_empty() {
            Some(0)
        } else {
            fs::fuzzy(&name, needle)
        };
        let Some(score) = score else { continue };
        let path = dir.join(&name);
        found.push((
            score,
            path.is_dir(),
            name,
            path.to_string_lossy().into_owned(),
        ));
    }
    found.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then(b.1.cmp(&a.1))
            .then_with(|| a.2.to_lowercase().cmp(&b.2.to_lowercase()))
    });
    jumps.extend(
        found
            .into_iter()
            .take(limit)
            .map(|(_, d, n, p)| (n, p, d))
            .filter(|(_, p, _)| !jumps.iter().any(|(_, q, _)| q == p))
            .collect::<Vec<_>>(),
    );
    jumps.truncate(limit);
    jumps
}

// The entries of new that are not already among shown (by path), in their order
fn missing(shown: &[fs::Entry], new: Vec<fs::Entry>) -> Vec<fs::Entry> {
    let have: HashSet<&str> = shown.iter().map(|e| e.path.as_str()).collect();
    new.into_iter()
        .filter(|e| !have.contains(e.path.as_str()))
        .collect()
}

fn base(p: &str) -> String {
    Path::new(p)
        .file_name()
        .map_or(p.to_string(), |n| n.to_string_lossy().into_owned())
}

/// A row number as Qt counts them (a folder never holds 2^31 entries)
fn qt_row(i: usize) -> i32 {
    i32::try_from(i).unwrap_or(i32::MAX)
}

// QML invokables: cxx-qt calls them on the object, many do not read it
#[expect(clippy::unused_self)]
impl FolderModel {
    fn row(&self, row: i32) -> Option<&fs::Entry> {
        usize::try_from(row).ok().and_then(|r| self.rows.get(r))
    }

    fn row_of(&self, name: &str) -> i32 {
        self.rows
            .iter()
            .position(|e| e.name == name)
            .map_or(0, qt_row)
    }

    // Current list filtered (hidden) and sorted, without re-reading the disk
    fn filtered(&self) -> Vec<fs::Entry> {
        let (hidden, key, desc) = (
            self.show_hidden,
            fs::Key::from(self.sort_key),
            self.sort_desc,
        );
        let needle = self.filter.to_string();
        let now = unix_now();
        let query = Query::parse(&needle, now);
        // A filter being typed ("type:") and no word: the folder stays, nothing is searched yet
        if !query.is_empty() {
            // Fuzzy search on the relative path, in the whole subtree (without an index, the folder alone);
            // the results shown by the assistant stay the only source in their mode. Best score first.
            let source = match (&self.index, self.results.is_empty()) {
                (Some(i), true) => i,
                _ => &self.all,
            };
            let mut scored: Vec<(i64, &fs::Entry)> = source
                .iter()
                .filter(|e| hidden || !e.name.split('/').any(|c| c.starts_with('.')))
                .filter(|e| self.picked(e) && query.matches(e, now))
                .filter_map(|e| {
                    // Filters alone: the biggest first, else the latest first, else by name
                    let score = if !query.words.is_empty() {
                        fs::fuzzy(&e.name, &query.words)?
                    } else if query.by_size() {
                        i64::try_from(e.size).unwrap_or(i64::MAX)
                    } else if query.by_date() {
                        e.mtime
                    } else {
                        0
                    };
                    Some((score, e))
                })
                .collect();
            crate::query::best(&mut scored, 500, |a, b| {
                b.0.cmp(&a.0)
                    .then_with(|| fs::natural(&a.1.name, &b.1.name))
            });
            // Metadata read only for the best results (the index does not carry it)
            return scored
                .into_iter()
                .map(|(_, e)| match fs::entry(Path::new(&e.path)) {
                    Some(n) => fs::Entry {
                        name: e.name.clone(),
                        ..n
                    },
                    None => e.clone(),
                })
                .collect();
        }
        let mut rows: Vec<fs::Entry> = self
            .all
            .iter()
            .filter(|e| (hidden || !e.hidden()) && self.picked(e))
            .cloned()
            .collect();
        fs::sort(&mut rows, key, desc);
        rows
    }

    // File chooser: only folders in "choose a folder" mode, otherwise the files of the chosen filter
    fn picked(&self, e: &fs::Entry) -> bool {
        let Some(p) = pick::get() else { return true };
        if p.directory {
            return e.is_dir;
        }
        match usize::try_from(self.pick_filter)
            .ok()
            .and_then(|i| p.filters.get(i))
        {
            Some(f) => e.is_dir || f.matches(&e.name, icons::mime_type(&e.name).as_deref()),
            None => true,
        }
    }

    pub fn set_pick_filter(mut self: Pin<&mut Self>, index: i32) {
        self.as_mut().rust_mut().pick_filter = index;
        self.as_mut().rebuild();
        self.as_mut().changed();
    }

    fn set_status(mut self: Pin<&mut Self>) {
        let n = self.rows.len();
        let free = fs::free(Path::new(&self.dir)).map(fs::size);
        let searching = !self.filter.to_string().trim().is_empty() || !self.results.is_empty();
        let status = match free {
            _ if searching => i18n::trf("%1 found", &[&fs::count(n)]),
            Some(f) => i18n::trf("%1, %2 available", &[&fs::count(n), &f]),
            None => fs::count(n),
        };
        let mut r = self.as_mut().rust_mut();
        r.status = QString::from(&status);
        r.now = unix_now();
    }

    // A change of every row, inside the reset the views expect around it
    fn reset_with(mut self: Pin<&mut Self>, change: impl FnOnce(Pin<&mut Self>)) {
        // SAFETY: begin and end are paired around the change, on the interface thread, as Qt requires of a model
        unsafe { self.as_mut().begin_reset_model() };
        change(self.as_mut());
        // SAFETY: closes the reset opened above
        unsafe { self.as_mut().end_reset_model() };
    }

    // Removes the row `i` (which exists), telling the views
    fn remove_row(mut self: Pin<&mut Self>, i: usize) {
        let row = qt_row(i);
        // SAFETY: begin and end are paired around the removal of exactly that row, which exists, as Qt requires
        unsafe {
            self.as_mut()
                .begin_remove_rows(&QModelIndex::default(), row, row);
        }
        self.as_mut().rust_mut().rows.remove(i);
        // SAFETY: closes the removal opened above
        unsafe { self.as_mut().end_remove_rows() };
    }

    // Inserts `rows` at `at` (at most the number of rows), telling the views
    fn insert_rows(
        mut self: Pin<&mut Self>,
        at: usize,
        rows: impl ExactSizeIterator<Item = fs::Entry>,
    ) {
        if rows.len() == 0 {
            return;
        }
        let (first, last) = (qt_row(at), qt_row(at + rows.len() - 1));
        // SAFETY: begin and end are paired around the insertion of exactly these rows, as Qt requires
        unsafe {
            self.as_mut()
                .begin_insert_rows(&QModelIndex::default(), first, last);
        }
        self.as_mut().rust_mut().rows.splice(at..at, rows);
        // SAFETY: closes the insertion opened above
        unsafe { self.as_mut().end_insert_rows() };
    }

    // Replaces the list (new folder, sort, hidden): the view starts again from zero
    fn rebuild(mut self: Pin<&mut Self>) {
        let rows = self.filtered();
        self.as_mut().rust_mut().held = false;
        self.as_mut().reset_with(|mut m| {
            m.as_mut().rust_mut().rows = rows;
            m.set_status();
        });
    }

    pub fn hold(mut self: Pin<&mut Self>) {
        if !self.filter.to_string().trim().is_empty() {
            self.as_mut().rust_mut().held = true;
        }
    }

    // The index grew (or was read again) during a search. Results in use: no row moves. Otherwise best first.
    fn refresh_results(mut self: Pin<&mut Self>) {
        let started = Instant::now();
        let new = self.filtered();
        if self.held {
            self.as_mut().keep_and_append(new);
        } else if !self
            .rows
            .iter()
            .map(|e| &e.path)
            .eq(new.iter().map(|e| &e.path))
        {
            self.as_mut()
                .reset_with(|mut m| m.as_mut().rust_mut().rows = new);
        }
        self.as_mut().set_status();
        // Matching and reading 500 results runs on the interface thread: never more than a quarter of its time
        let pause = (started.elapsed() * 4).max(Duration::from_millis(300));
        self.as_mut().rust_mut().next_refresh = Some(Instant::now() + pause);
        self.as_mut().changed();
    }

    // The rows shown stay in place (the ones no longer on the disk leave), the new results go after them
    fn keep_and_append(mut self: Pin<&mut Self>, new: Vec<fs::Entry>) {
        let kept: HashSet<&str> = new.iter().map(|e| e.path.as_str()).collect();
        for i in (0..self.rows.len()).rev() {
            let path = &self.rows[i].path;
            if !kept.contains(path.as_str()) && Path::new(path).symlink_metadata().is_err() {
                self.as_mut().remove_row(i);
            }
        }
        let added = missing(&self.rows, new);
        let end = self.rows.len();
        self.as_mut().insert_rows(end, added.into_iter());
    }

    // Same folder re-read: only the rows added, removed or modified move, the view keeps its position
    fn apply(mut self: Pin<&mut Self>) {
        type Key<'a> = (&'a str, u64, i64, bool);
        fn key(e: &fs::Entry) -> Key<'_> {
            (&e.path, e.size, e.mtime, e.is_dir)
        }
        let new = self.filtered();
        if self.held && !self.filter.to_string().trim().is_empty() {
            self.as_mut().keep_and_append(new);
            self.as_mut().set_status();
            self.as_mut().changed();
            self.as_mut().queue_thumbs();
            return;
        }
        let new_keys: HashSet<Key> = new.iter().map(key).collect();
        let changes = {
            let old_keys: HashSet<Key> = self.rows.iter().map(key).collect();
            self.rows
                .iter()
                .filter(|e| !new_keys.contains(&key(e)))
                .count()
                + new.iter().filter(|e| !old_keys.contains(&key(e))).count()
        };
        if changes > 200 {
            drop(new_keys);
            self.as_mut()
                .reset_with(|mut m| m.as_mut().rust_mut().rows = new);
        } else {
            for i in (0..self.rows.len()).rev() {
                if !new_keys.contains(&key(&self.rows[i])) {
                    self.as_mut().remove_row(i);
                }
            }
            // The remaining rows are in the order of new: insert the missing ones in their place (a copy each: at most
            // 200, and `new_keys` borrows `new`)
            for (i, e) in new.iter().enumerate() {
                if self.rows.get(i).is_none_or(|o| key(o) != key(e)) {
                    self.as_mut().insert_rows(i, std::iter::once(e.clone()));
                }
            }
        }
        self.as_mut().set_status();
        self.as_mut().changed();
        self.as_mut().queue_thumbs();
    }

    // Generates in the background the missing PDF and video thumbnails of the folder (40 at most, one batch at a time)
    fn queue_thumbs(self: Pin<&mut Self>) {
        let todo: Vec<(String, PathBuf, bool)> = self
            .rows
            .iter()
            .filter(|e| icons::is_pdf(e) || icons::is_video(e))
            .map(|e| (e.path.clone(), thumb_path(e), icons::is_video(e)))
            .filter(|(_, t, _)| !thumb_known(t))
            .take(40)
            .collect();
        if todo.is_empty() || self.thumbing.swap(true, Ordering::SeqCst) {
            return;
        }
        let (qt, thumbing) = (self.qt_thread(), self.thumbing.clone());
        std::thread::spawn(move || {
            for (src, out, video) in todo {
                let Some(dir) = out.parent() else { continue };
                if video {
                    let mut made = false;
                    scrub::frames(&src, dir, 1, || true, |_| made = true);
                    if made {
                        let _ = qt.queue(move |mut m| m.as_mut().thumb_ready(&QString::from(&src)));
                    }
                    continue;
                }
                let _ = std::fs::create_dir_all(dir);
                let stem = out.with_extension("");
                let ok = Command::new("pdftoppm")
                    .args([
                        "-png",
                        "-f",
                        "1",
                        "-l",
                        "1",
                        "-scale-to",
                        "96",
                        "-singlefile",
                        &src,
                    ])
                    .arg(&stem)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status()
                    .is_ok_and(|s| s.success());
                if ok {
                    let _ = qt.queue(move |mut m| m.as_mut().thumb_ready(&QString::from(&src)));
                }
            }
            thumbing.store(false, Ordering::SeqCst);
        });
    }

    fn scrub(self: Pin<&mut Self>, path: &QString) {
        let path = path.to_string();
        let Some(e) = self.rows.iter().find(|e| e.path == path) else {
            return;
        };
        let dir = scrub::dir(&cache_home(), &path, e.mtime, e.size);
        let turn = self.scrub_gen.fetch_add(1, Ordering::SeqCst) + 1;
        let (qt, latest) = (self.qt_thread(), self.scrub_gen.clone());
        std::thread::spawn(move || {
            scrub::frames(
                &path,
                &dir,
                scrub::FRAMES,
                || latest.load(Ordering::SeqCst) == turn,
                |count| {
                    let (path, dir) = (path.clone(), dir.display().to_string());
                    let _ = qt.queue(move |mut m| {
                        m.as_mut().scrub_ready(
                            &QString::from(&path),
                            &QString::from(&dir),
                            i32::try_from(count).unwrap_or(0),
                            i32::try_from(scrub::FRAMES).unwrap_or(0),
                        );
                    });
                },
            );
        });
    }

    fn scrub_stop(&self) {
        self.scrub_gen.fetch_add(1, Ordering::SeqCst);
    }

    // Builds in the background the index of all levels under the folder shown (300,000 items at most); the
    // search extends as the batches arrive
    fn watch_columns(mut self: Pin<&mut Self>, paths: &QString) {
        let dirs: Vec<PathBuf> = paths
            .to_string()
            .lines()
            .filter(|l| !l.is_empty())
            .map(PathBuf::from)
            .collect();
        if self.column_watcher.is_none() {
            if dirs.is_empty() {
                return;
            }
            let qt = self.qt_thread();
            self.as_mut().rust_mut().column_watcher = Watcher::new(move || {
                let _ = qt.queue(qobject::FolderModel::columns_changed);
            });
        }
        if let Some(w) = &self.column_watcher {
            w.watch_names(&dirs);
        }
    }

    fn start_index(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().index = None;
        self.as_mut().rust_mut().indexing = false;
        if self.dir.is_empty() || !self.results.is_empty() {
            return;
        }
        {
            let mut r = self.as_mut().rust_mut();
            r.index_metadata = Query::parse(&r.filter.to_string(), 0).needs_metadata();
            r.index = Some(Vec::new());
            r.indexing = true;
            r.next_refresh = None;
        }
        self.walk_index(true);
    }

    // The folder changed during a search: the index is read again aside, and replaces the one in use once
    // complete (emptying it would empty the results). A walk in progress is left to finish.
    fn update_index(self: Pin<&mut Self>) {
        if self.index.is_none() {
            self.start_index();
        } else if !self.indexing {
            self.walk_index(false);
        }
    }

    // live: the batches go into the index in use and show as they come; otherwise all at once at the end
    fn walk_index(self: Pin<&mut Self>, live: bool) {
        let generation = self.index_gen.clone();
        let serial = generation.fetch_add(1, Ordering::SeqCst) + 1;
        let (dir, hidden) = (PathBuf::from(&self.dir), self.show_hidden);
        let metadata = self.index_metadata;
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let mut aside = Vec::new();
            fs::walk(&dir, hidden, metadata, 300_000, |batch| {
                if generation.load(Ordering::SeqCst) != serial {
                    return false;
                }
                if !live {
                    aside.extend(batch);
                    return true;
                }
                let _ = qt.queue(move |mut m| {
                    if m.index_gen.load(Ordering::SeqCst) == serial {
                        if let Some(i) = m.as_mut().rust_mut().index.as_mut() {
                            i.extend(batch);
                        }
                        if m.next_refresh.is_none_or(|t| Instant::now() >= t) {
                            m.as_mut().refresh_results();
                        }
                    }
                });
                true
            });
            let _ = qt.queue(move |mut m| {
                if m.index_gen.load(Ordering::SeqCst) == serial {
                    if !live {
                        m.as_mut().rust_mut().index = Some(aside);
                    }
                    m.as_mut().rust_mut().indexing = false;
                    // The last batches, which may have come during a pause
                    m.as_mut().refresh_results();
                    m.as_mut().index_ready();
                }
            });
        });
    }

    // Drops the index (filter cleared, other folder): the computation in progress stops
    fn drop_index(mut self: Pin<&mut Self>) {
        self.index_gen.fetch_add(1, Ordering::SeqCst);
        let mut r = self.as_mut().rust_mut();
        r.index = None;
        r.indexing = false;
    }

    // Re-reads the folder shown in place; false if it can no longer be read
    fn reload_rows(mut self: Pin<&mut Self>) -> bool {
        // Results shown: the folder is not re-read, each result is, and the ones that disappeared are removed
        if !self.results.is_empty() {
            let all: Vec<fs::Entry> = self
                .all
                .iter()
                // A network address (the shares of a server) is not on the disk: it stays as it is
                .filter_map(|e| {
                    if e.path.contains("://") {
                        Some(e.clone())
                    } else {
                        fs::entry(Path::new(&e.path)).map(|n| fs::Entry {
                            name: e.name.clone(),
                            ..n
                        })
                    }
                })
                .collect();
            self.as_mut().rust_mut().all = all;
            self.as_mut().apply();
            return true;
        }
        match fs::list(Path::new(&self.dir)) {
            Ok(all) => {
                self.as_mut().rust_mut().all = all;
                if self.filter.is_empty() {
                    self.as_mut().drop_index();
                } else {
                    self.as_mut().update_index();
                }
                self.as_mut().apply();
                true
            }
            Err(_) => false,
        }
    }

    // Change seen by inotify: re-reading of the folder on a thread (a big folder does not freeze the window), or, if the
    // folder disappeared, the closest folder that exists. One re-read at a time: a change that arrives
    // meanwhile asks for another one as soon as the first ends.
    fn live_reload(mut self: Pin<&mut Self>) {
        if self.dir.is_empty() {
            return;
        }
        // Results shown (assistant): re-reading of the results only, in place
        if !self.results.is_empty() {
            self.as_mut().reload_rows();
            self.as_mut().reloaded();
            return;
        }
        if self.reloading.swap(true, Ordering::SeqCst) {
            self.reload_again.store(true, Ordering::SeqCst);
            return;
        }
        let (dir, qt) = (self.dir.clone(), self.qt_thread());
        std::thread::spawn(move || {
            let listing = fs::list(Path::new(&dir));
            let _ = qt.queue(move |mut m| {
                m.reloading.store(false, Ordering::SeqCst);
                if m.dir == dir {
                    if let Ok(all) = listing {
                        m.as_mut().rust_mut().all = all;
                        if m.filter.is_empty() {
                            m.as_mut().drop_index();
                        } else {
                            m.as_mut().update_index();
                        }
                        m.as_mut().apply();
                    } else {
                        let mut p = PathBuf::from(&m.dir);
                        while !p.is_dir() && p.pop() {}
                        m.as_mut().navigate(p, None);
                    }
                    m.as_mut().reloaded();
                }
                if m.reload_again.swap(false, Ordering::SeqCst) {
                    m.live_reload();
                }
            });
        });
    }

    // Loads dir; select: name to select. Failure: the folder shown does not change, the error goes to the status bar
    fn load(mut self: Pin<&mut Self>, dir: &Path, select: Option<&str>) -> Result<i32, ()> {
        match fs::list(dir) {
            Ok(all) => {
                let dir = dir.to_string_lossy().into_owned();
                let mut r = self.as_mut().rust_mut();
                r.all = all;
                r.path = QString::from(&dir);
                r.in_trash = Path::new(&dir) == ops::trash_files();
                if let Some(w) = &r.watcher {
                    w.watch(Path::new(&dir));
                }
                r.shown = QString::from(&dir);
                r.dir = dir;
                r.error = QString::default();
                r.filter = QString::default();
                r.results = QString::default();
                self.as_mut().drop_index();
                self.as_mut().rebuild();
                self.as_mut().queue_thumbs();
                let row = select.map_or(0, |n| self.row_of(n));
                self.as_mut().update_history_flags();
                Ok(row)
            }
            Err(e) => {
                let name = dir
                    .file_name()
                    .map_or("/".into(), |n| n.to_string_lossy().into_owned());
                let msg = i18n::trf("Cannot open “%1”: %2", &[&name, &fs::error(&e)]);
                self.as_mut().rust_mut().error = QString::from(&msg);
                self.as_mut().changed();
                Err(())
            }
        }
    }

    fn update_history_flags(mut self: Pin<&mut Self>) {
        let mut r = self.as_mut().rust_mut();
        r.can_back = !r.history_back.is_empty();
        r.can_forward = !r.history_forward.is_empty();
        self.as_mut().changed();
    }

    // Goes to target keeping the history; a file opens its folder and selects it
    fn navigate(mut self: Pin<&mut Self>, target: PathBuf, select: Option<String>) -> i32 {
        let (dir, select) = if !target.is_dir() && target.parent().is_some() && target.exists() {
            let name = target.file_name().map(|n| n.to_string_lossy().into_owned());
            (
                target.parent().unwrap_or(Path::new("/")).to_path_buf(),
                name,
            )
        } else {
            (target, select)
        };
        if dir.to_string_lossy() == self.dir {
            self.as_mut().close_results();
            // The spare's warm folder is the one asked for: its visit counts now
            if crate::spare::take_warm() && dir != ops::trash_files() {
                visits::record(&dir.to_string_lossy());
            }
            return select.map_or(-1, |n| self.row_of(&n));
        }
        let previous = self.dir.clone();
        match self.as_mut().load(&dir, select.as_deref()) {
            Ok(row) => {
                // The spare loads its first folder while it waits: not a visit, and not a history entry either
                let warm_before = crate::spare::take_warm();
                if dir != ops::trash_files() {
                    if crate::spare::waiting() {
                        crate::spare::note_warm();
                    } else {
                        visits::record(&dir.to_string_lossy());
                    }
                }
                if !previous.is_empty() && !warm_before {
                    let mut r = self.as_mut().rust_mut();
                    r.history_back.push(previous);
                    r.history_forward.clear();
                    self.as_mut().update_history_flags();
                }
                row
            }
            Err(()) => -1,
        }
    }

    pub fn show_results(mut self: Pin<&mut Self>, title: &QString, paths: &QString) {
        if self.dir.is_empty() {
            return;
        }
        let found: Vec<fs::Entry> = paths_of(paths)
            .iter()
            .take(2000)
            .filter_map(|p| fs::entry(Path::new(p)))
            .collect();
        // Name = path relative to the closest common folder (two results can carry the same name)
        let mut common: Vec<&str> = Vec::new();
        for (i, e) in found.iter().enumerate() {
            let parts: Vec<&str> = e.path.split('/').collect();
            let dirs = &parts[..parts.len() - 1];
            if i == 0 {
                common = dirs.to_vec();
            } else {
                let n = common.iter().zip(dirs).take_while(|(a, b)| a == b).count();
                common.truncate(n);
            }
        }
        let shown = if common.len() > 1 {
            common.join("/")
        } else {
            "/".into()
        };
        let prefix = format!("{}/", shown.trim_end_matches('/'));
        let all: Vec<fs::Entry> = found
            .iter()
            .map(|e| fs::Entry {
                name: e.path.strip_prefix(&prefix).unwrap_or(&e.path).to_string(),
                ..e.clone()
            })
            .collect();
        let mut r = self.as_mut().rust_mut();
        r.all = all;
        r.filter = QString::default();
        r.results = if title.is_empty() {
            QString::from("…")
        } else {
            title.clone()
        };
        r.shown = QString::from(&shown);
        self.as_mut().drop_index();
        self.as_mut().rebuild();
        self.as_mut().changed();
    }

    pub fn show_network(mut self: Pin<&mut Self>, title: &QString) {
        if self.dir.is_empty() {
            return;
        }
        let all: Vec<fs::Entry> = volumes::network()
            .into_iter()
            .filter_map(|v| {
                let mount = v.mount?;
                fs::entry(Path::new(&mount)).map(|e| fs::Entry {
                    name: v.name.clone(),
                    ..e
                })
            })
            .collect();
        let dir = QString::from(&self.dir);
        let mut r = self.as_mut().rust_mut();
        r.all = all;
        r.filter = QString::default();
        r.results = title.clone();
        r.shown = dir;
        self.as_mut().drop_index();
        self.as_mut().rebuild();
        self.as_mut().changed();
    }

    pub fn show_shares(mut self: Pin<&mut Self>, title: &QString, base: &QString, names: &QString) {
        if self.dir.is_empty() {
            return;
        }
        let base = base.to_string();
        let all: Vec<fs::Entry> = names
            .to_string()
            .lines()
            .filter(|n| !n.is_empty())
            .map(|n| fs::Entry {
                name: n.to_string(),
                path: format!("{base}{n}"),
                is_dir: true,
                size: 0,
                mtime: 0,
                exec: false,
                created: 0,
                mode: 0,
                uid: 0,
                kind: i18n::tr("Share").to_string(),
            })
            .collect();
        let dir = QString::from(&self.dir);
        let mut r = self.as_mut().rust_mut();
        r.all = all;
        r.filter = QString::default();
        r.results = title.clone();
        r.shown = dir;
        self.as_mut().drop_index();
        self.as_mut().rebuild();
        self.as_mut().changed();
    }

    pub fn close_results(mut self: Pin<&mut Self>) {
        if !self.results.is_empty() {
            let dir = QString::from(&self.dir);
            let mut r = self.as_mut().rust_mut();
            r.results = QString::default();
            r.shown = dir;
            self.as_mut().reload_rows();
            self.as_mut().changed();
        }
    }

    pub fn go(mut self: Pin<&mut Self>, path: &QString) -> i32 {
        let first = self.dir.is_empty();
        let base = if first { home() } else { self.dir.clone() };
        let target = normalize(&path.to_string(), &base);
        let row = self.as_mut().navigate(target, None);
        // First folder not found: the home folder, the error stays shown
        if row < 0 && first {
            let error = self.error.clone();
            let row = self.as_mut().navigate(PathBuf::from(home()), None);
            self.as_mut().rust_mut().error = error;
            self.as_mut().changed();
            return row;
        }
        row
    }

    pub fn activate(mut self: Pin<&mut Self>, row: i32) -> i32 {
        let Some(e) = self.row(row).cloned() else {
            return -1;
        };
        // A share of a server (a network address, not a folder yet): the window connects it, then opens it
        if e.is_dir && e.path.starts_with("smb://") {
            self.as_mut().connect_requested(&QString::from(&e.path));
            return -1;
        }
        if e.is_dir {
            return self.navigate(PathBuf::from(&e.path), None);
        }
        // An archive is extracted here (fili-archive), with Casier's password prompt if it is protected
        if archive_stem(&e.name).is_some() && !self.in_trash {
            self.start_archive(vec![e.path.clone()], None, String::new());
            return -1;
        }
        // An empty file (0 bytes) has no content to recognize: xdg-open takes it for "application/x-zerosize" and
        // opens nothing. It is opened with the application of its type according to the name (no known extension: text).
        if e.size == 0 {
            let mime = icons::mime_type(&e.name).unwrap_or_else(|| "text/plain".into());
            if let Some(app) = apps::for_mime(&mime).into_iter().next()
                && let Some((program, args)) = apps::command(&app, &e.path).split_first()
            {
                spawn_detached(Command::new(program).args(args).current_dir(&self.dir));
                return -1;
            }
        }
        // The default application of the type is launched directly, like Open With does (xdg-open stays the fallback,
        // and the way for terminal programs): its window, if it already exists, is raised
        let app = icons::mime_type(&e.name)
            .and_then(|m| apps::for_mime(&m).into_iter().next())
            .filter(|a| !a.terminal);
        let names = app.as_ref().map(apps::window_names).unwrap_or_default();
        let before = if names.is_empty() {
            Vec::new()
        } else {
            crate::window::snapshot()
        };
        match app.as_ref().map(|a| apps::command(a, &e.path)) {
            Some(argv) if !argv.is_empty() => spawn_detached(
                Command::new(&argv[0])
                    .args(&argv[1..])
                    .current_dir(&self.dir),
            ),
            _ => spawn("xdg-open", &e.path, Path::new(&self.dir)),
        }
        crate::window::raise_existing(&before, &names);
        -1
    }

    // Parent folder, the folder left selected (Finder)
    pub fn up(self: Pin<&mut Self>) -> i32 {
        let here = PathBuf::from(&self.dir);
        let Some(parent) = here.parent() else {
            return -1;
        };
        let name = here.file_name().map(|n| n.to_string_lossy().into_owned());
        self.navigate(parent.to_path_buf(), name)
    }

    // Back and forward: the folder left is selected if it is in the one we arrive in
    fn jump(mut self: Pin<&mut Self>, forward: bool) -> i32 {
        let target = {
            let mut r = self.as_mut().rust_mut();
            let stack = if forward {
                &mut r.history_forward
            } else {
                &mut r.history_back
            };
            match stack.pop() {
                Some(t) => t,
                None => return -1,
            }
        };
        let here = self.dir.clone();
        let select = Path::new(&here)
            .strip_prefix(&target)
            .ok()
            .and_then(|rel| rel.components().next())
            .map(|c| c.as_os_str().to_string_lossy().into_owned());
        if let Ok(row) = self.as_mut().load(Path::new(&target), select.as_deref()) {
            let mut r = self.as_mut().rust_mut();
            if forward {
                r.history_back.push(here);
            } else {
                r.history_forward.push(here);
            }
            self.as_mut().update_history_flags();
            row
        } else {
            // Folder gone: removed from the history
            self.as_mut().update_history_flags();
            -1
        }
    }

    pub fn back(self: Pin<&mut Self>) -> i32 {
        self.jump(false)
    }

    pub fn forward(self: Pin<&mut Self>) -> i32 {
        self.jump(true)
    }

    fn selected_name(&self, row: i32) -> Option<String> {
        self.row(row).map(|e| e.name.clone())
    }

    pub fn refresh(mut self: Pin<&mut Self>, row: i32) -> i32 {
        let name = self.selected_name(row);
        let dir = PathBuf::from(&self.dir);
        self.as_mut().load(&dir, name.as_deref()).unwrap_or(-1)
    }

    // Same column: reversed order; other column: ascending
    pub fn sort_by(mut self: Pin<&mut Self>, key: i32, row: i32) -> i32 {
        let name = self.selected_name(row);
        let mut r = self.as_mut().rust_mut();
        if r.sort_key == key {
            r.sort_desc = !r.sort_desc;
        } else {
            r.sort_key = key;
            r.sort_desc = false;
        }
        self.as_mut().rebuild();
        self.as_mut().changed();
        name.map_or(0, |n| self.row_of(&n))
    }

    pub fn toggle_hidden(mut self: Pin<&mut Self>, row: i32) -> i32 {
        let name = self.selected_name(row);
        let mut r = self.as_mut().rust_mut();
        r.show_hidden = !r.show_hidden;
        ui_store("hidden", if r.show_hidden { "1" } else { "0" });
        if !self.filter.is_empty() {
            self.as_mut().start_index();
        }
        self.as_mut().rebuild();
        self.as_mut().changed();
        name.map_or(0, |n| self.row_of(&n))
    }

    pub fn set_filter(mut self: Pin<&mut Self>, text: &QString) {
        self.as_mut().rust_mut().filter = text.clone();
        let missing_metadata =
            !self.index_metadata && Query::parse(&text.to_string(), 0).needs_metadata();
        if text.to_string().trim().is_empty() {
            self.as_mut().drop_index();
        } else if self.index.is_none() || missing_metadata {
            self.as_mut().start_index();
        }
        self.as_mut().rebuild();
        self.as_mut().changed();
    }

    // Quick look (~/.local/bin/quicklook): started again on the same file, it closes
    pub fn quicklook(&self, path: &QString) {
        spawn(&bin("quicklook"), &path.to_string(), Path::new(&self.dir));
    }

    // Keyboard input: first row whose name starts with prefix (ignoring case and accents)
    pub fn find(&self, prefix: &QString) -> i32 {
        let p = prefix.to_string();
        self.rows
            .iter()
            .position(|e| fs::starts_with(&e.name, &p))
            .map_or(-1, qt_row)
    }

    pub fn path_at(&self, row: i32) -> QString {
        QString::from(self.row(row).map_or("", |e| e.path.as_str()))
    }

    pub fn find_name(&self, name: &QString) -> i32 {
        let n = name.to_string();
        self.rows
            .iter()
            .position(|e| e.name == n)
            .map_or(-1, qt_row)
    }

    pub fn clear_error(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().error = QString::default();
        self.as_mut().changed();
    }

    pub fn has(&self, path: &QString) -> bool {
        let p = path.to_string();
        self.rows.iter().any(|e| e.path == p)
    }

    pub fn with_filter(&self, text: &QString, filter: &QString) -> QString {
        QString::from(&crate::query::with_filter(
            &text.to_string(),
            &filter.to_string(),
        ))
    }

    pub fn matching(&self, pattern: &QString) -> QString {
        let p = pattern.to_string();
        QString::from(
            &self
                .rows
                .iter()
                .filter(|e| fs::glob_match(&e.name, &p))
                .map(|e| e.path.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
        )
    }

    pub fn same_kind(&self, paths: &QString) -> QString {
        let list = paths_of(paths);
        let kinds: Vec<&str> = self
            .rows
            .iter()
            .filter(|e| list.contains(&e.path))
            .map(|e| e.kind.as_str())
            .collect();
        QString::from(
            &self
                .rows
                .iter()
                .filter(|e| kinds.contains(&e.kind.as_str()))
                .map(|e| e.path.as_str())
                .collect::<Vec<_>>()
                .join("\n"),
        )
    }

    pub fn describe(&self, paths: &QString) -> QString {
        let list = paths_of(paths);
        let entries: Vec<&fs::Entry> = list
            .iter()
            .filter_map(|p| self.rows.iter().find(|e| e.path == *p))
            .collect();
        let text = match entries.as_slice() {
            [] => return QString::default(),
            [e] => {
                let what = if e.is_dir {
                    let n = std::fs::read_dir(&e.path).map_or(0, std::iter::Iterator::count);
                    fs::count(n)
                } else {
                    fs::size(e.size)
                };
                i18n::trf("%1 — %2", &[&e.name, &what])
            }
            many => {
                let total: u64 = many.iter().filter(|e| !e.is_dir).map(|e| e.size).sum();
                let head = i18n::trf("%1 of %2 selected", &[&many.len(), &self.rows.len()]);
                if total > 0 {
                    i18n::trf("%1, %2", &[&head, &fs::size(total)])
                } else {
                    head
                }
            }
        };
        QString::from(&text)
    }

    pub fn path_is_dir(&self, path: &QString) -> bool {
        let p = path.to_string();
        self.rows.iter().any(|e| e.path == p && e.is_dir)
    }

    pub fn uris(&self, paths: &QString) -> QString {
        let list: Vec<String> = paths_of(paths)
            .iter()
            .map(|p| format!("file://{}", ops::encode(p)))
            .collect();
        QString::from(&list.join("\r\n"))
    }

    fn fail(mut self: Pin<&mut Self>, msg: &str) {
        self.as_mut().rust_mut().error = QString::from(msg);
        self.as_mut().changed();
    }

    fn push_undo(mut self: Pin<&mut Self>, u: Undo) {
        {
            let mut s = shared();
            s.undo.push(u);
            if s.undo.len() > 20 {
                s.undo.remove(0);
            }
        }
        self.as_mut().rust_mut().can_undo = true;
    }

    // canUndo again from what the views share (another pane may have pushed or undone an operation); emits changed
    // when it differs
    pub fn sync_shared(mut self: Pin<&mut Self>) {
        let undo = !shared().undo.is_empty();
        if self.can_undo != undo {
            self.as_mut().rust_mut().can_undo = undo;
            self.as_mut().changed();
        }
    }

    // After a synchronous operation: re-read the folder; returns the row carrying name, otherwise the closest to near
    fn settle(mut self: Pin<&mut Self>, name: Option<&str>, near: i32) -> i32 {
        self.as_mut().reload_rows();
        self.as_mut().changed();
        match name.map(|n| self.find_name(&QString::from(n))) {
            Some(r) if r >= 0 => r,
            _ if self.rows.is_empty() => -1,
            _ => near.clamp(0, qt_row(self.rows.len()) - 1),
        }
    }

    // Copy and cut also put the files in the Wayland clipboard (text/uri-list): other
    // applications can paste them. "Cut" exists only here, as long as the clipboard has not changed.
    pub fn copy(mut self: Pin<&mut Self>, paths: &QString) {
        let list = paths_of(paths);
        clip_set(&list);
        self.as_mut().rust_mut().can_paste = !list.is_empty();
        {
            let mut s = shared();
            s.clipboard = list;
            s.clip_cut = false;
        }
        self.as_mut().changed();
    }

    pub fn cut(mut self: Pin<&mut Self>, paths: &QString) {
        if self.in_trash {
            return self.fail(i18n::tr("Items in the Trash cannot be cut"));
        }
        self.as_mut().copy(paths);
        shared().clip_cut = true;
    }

    pub fn refresh_paste(mut self: Pin<&mut Self>) {
        let has = clip_has_files() || !shared().clipboard.is_empty();
        if self.can_paste != has {
            self.as_mut().rust_mut().can_paste = has;
            self.as_mut().changed();
        }
    }

    pub fn paste(mut self: Pin<&mut Self>) {
        if !self.results.is_empty() {
            return self.fail(i18n::tr("Close the results first"));
        }
        if self.in_trash {
            return self.fail(i18n::tr("Nothing can be pasted into the Trash"));
        }
        // The system clipboard first (copied here or in another application), otherwise the internal copy
        let (items, cut) = {
            let s = shared();
            match clip_get() {
                Some((items, cut)) => {
                    let ours = items == s.clipboard;
                    (items, cut.unwrap_or(ours && s.clip_cut))
                }
                None => (s.clipboard.clone(), s.clip_cut),
            }
        };
        let dir = self.dir.clone();
        let mode = if cut { Mode::Move } else { Mode::Copy };
        if cut {
            shared().clipboard.clear();
            self.as_mut().rust_mut().can_paste = false;
            clip_clear();
        }
        self.start_job(items, dir, mode);
    }

    // Drag and drop: copy if requested, otherwise move on the same volume and copy on another one. On the
    // trash: move to the trash. From the trash: copy.
    pub fn drop_items(mut self: Pin<&mut Self>, urls: &QString, dest: &QString, copy: bool) {
        let items: Vec<String> = paths_of(&QString::from(&urls.to_string().replace('\r', "")))
            .iter()
            .map(|u| normalize(u, "/").to_string_lossy().into_owned())
            .collect();
        let dest = normalize(&dest.to_string(), "/");
        if dest == ops::trash_files() {
            let list = QString::from(&items.join("\n"));
            self.as_mut().trash(&list, 0);
            return;
        }
        if !dest.is_dir() {
            return;
        }
        let mode = if copy || self.in_trash {
            Mode::Copy
        } else {
            Mode::Auto
        };
        self.start_job(items, dest.to_string_lossy().into_owned(), mode);
    }

    // Copy or move in the background: progress in the status bar, cancel (Esc) which removes the copy
    // in progress; what is already finished stays (and Ctrl+Z undoes it).
    // A name already taken elsewhere than in the source folder: we ask (replace, keep both, skip).
    fn start_job(mut self: Pin<&mut Self>, items: Vec<String>, dest: String, mode: Mode) {
        if items.is_empty() {
            return;
        }
        let clashes: Vec<String> = items
            .iter()
            .filter(|i| {
                let src = Path::new(i);
                src.parent() != Some(Path::new(&dest))
                    && src
                        .file_name()
                        .is_some_and(|n| ops::exists(&Path::new(&dest).join(n)))
            })
            .map(|i| base(i))
            .collect();
        if clashes.is_empty() {
            return self.run_job(items, dest, mode, Policy::Both);
        }
        self.as_mut().rust_mut().pending = Some((items, dest.clone(), mode));
        self.conflict(&QString::from(&clashes.join("\n")), &QString::from(&dest));
    }

    pub fn resolve_conflict(mut self: Pin<&mut Self>, choice: &QString) {
        let Some((items, dest, mode)) = self.as_mut().rust_mut().pending.take() else {
            return;
        };
        match choice.to_string().as_str() {
            "replace" => self.run_job(items, dest, mode, Policy::Replace),
            "both" => self.run_job(items, dest, mode, Policy::Both),
            "skip" => self.run_job(items, dest, mode, Policy::Skip),
            _ => {}
        }
    }

    // paired names (moved/created, src/dst) read better than renamed ones; one job, its steps read in order
    #[allow(clippy::similar_names, clippy::too_many_lines)]
    fn run_job(
        mut self: Pin<&mut Self>,
        items: Vec<String>,
        dest: String,
        mode: Mode,
        policy: Policy,
    ) {
        if items.is_empty() {
            return;
        }
        if self.busy {
            self.as_mut()
                .rust_mut()
                .queue
                .push((items, dest, mode, policy));
            self.as_mut().changed();
            return;
        }
        let label = job_label(&items, mode);
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut r = self.as_mut().rust_mut();
            r.busy = true;
            r.progress = -1.0;
            r.job = QString::from(&label);
            r.error = QString::default();
            r.cancel = cancel.clone();
        }
        self.as_mut().changed();
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let dest = PathBuf::from(dest);
            let total = items
                .iter()
                .map(|p| ops::tree_size(Path::new(p)))
                .sum::<u64>()
                .max(1);
            let (mut done, mut last) = (0u64, Instant::now());
            let (mut moved, mut created, mut replaced, mut error) =
                (Vec::new(), Vec::new(), Vec::new(), None);
            for item in &items {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let src = Path::new(item);
                let parent = src.parent().unwrap_or(Path::new("/"));
                let as_move = match mode {
                    Mode::Copy => false,
                    Mode::Move => true,
                    Mode::Auto => ops::same_volume(parent, &dest),
                };
                if as_move && parent == dest {
                    continue;
                }
                if dest.starts_with(src) {
                    error = Some(i18n::trf("Cannot put “%1” inside itself", &[&base(item)]));
                    break;
                }
                let mut progress = |n: u64| {
                    done += n;
                    if last.elapsed().as_millis() > 100 {
                        last = Instant::now();
                        // a progress fraction: the precision of a float is plenty
                        #[allow(clippy::cast_precision_loss)]
                        let f = done as f64 / total as f64;
                        let _ = qt.queue(move |mut m| {
                            m.as_mut().rust_mut().progress = f;
                            m.as_mut().changed();
                        });
                    }
                    !cancel.load(Ordering::Relaxed)
                };
                // Name already taken: skip, or put the old one in the trash (Ctrl+Z gives it back), otherwise a free name
                let target = dest.join(src.file_name().unwrap_or_default());
                let clash = target != src && ops::exists(&target);
                if clash && policy == Policy::Skip {
                    continue;
                }
                if clash && policy == Policy::Replace {
                    match ops::trash(&target) {
                        Ok(t) => replaced.push(t),
                        Err(e) => {
                            error = Some(i18n::trf(
                                "Cannot replace “%1”: %2",
                                &[&base(item), &fs::error(&e)],
                            ));
                            break;
                        }
                    }
                }
                let r = match (as_move, clash && policy == Policy::Replace) {
                    (true, true) => ops::move_to(src, target, &mut progress),
                    (false, true) => ops::copy_to(src, target, &mut progress),
                    (true, false) => ops::move_into(src, &dest, &mut progress),
                    (false, false) => ops::copy_into(src, &dest, &mut progress),
                };
                match r {
                    Ok(dst) if as_move => moved.push((src.to_path_buf(), dst)),
                    Ok(dst) => created.push(dst),
                    Err(e) if ops::is_cancel(&e) => break,
                    Err(e) => {
                        let (name, why) = (base(item), fs::error(&e));
                        error = Some(if as_move {
                            i18n::trf("Cannot move “%1”: %2", &[&name, &why])
                        } else {
                            i18n::trf("Cannot copy “%1”: %2", &[&name, &why])
                        });
                        break;
                    }
                }
            }
            let _ = qt.queue(move |mut m| {
                {
                    let mut r = m.as_mut().rust_mut();
                    r.busy = false;
                    r.progress = 0.0;
                    r.job = QString::default();
                    r.error = QString::from(&error.unwrap_or_default());
                }
                // The replaced ones first: Ctrl+Z undoes the copy, a second Ctrl+Z gives the old one back
                if !replaced.is_empty() {
                    m.as_mut().push_undo(Undo::Trash(replaced));
                }
                if !moved.is_empty() {
                    m.as_mut().push_undo(Undo::Moved(moved));
                }
                if !created.is_empty() {
                    m.as_mut().push_undo(Undo::Created(created));
                }
                m.as_mut().reload_rows();
                m.as_mut().changed();
                m.as_mut().reloaded();
                m.as_mut().next_job();
            });
        });
    }

    // The queue advances: the next copy or move starts as soon as the previous one ends
    fn next_job(mut self: Pin<&mut Self>) {
        if self.busy || self.queue.is_empty() {
            return;
        }
        let (items, dest, mode, policy) = self.as_mut().rust_mut().queue.remove(0);
        self.run_job(items, dest, mode, policy);
    }

    // Tasks for the task window, as JSON: the task in progress first, then the queue [{label, progress}]
    // New names of the batch (in display order), with their validity: valid name, no duplicate in the batch, no
    // existing item outside the batch that already carries this name
    fn bulk_plan(
        &self,
        paths: &QString,
        mode: &str,
        a: &str,
        b: &str,
        start: i32,
    ) -> Vec<(PathBuf, String, bool)> {
        let mut list = paths_of(paths);
        let order = |p: &String| {
            self.rows
                .iter()
                .position(|e| &e.path == p)
                .unwrap_or(usize::MAX)
        };
        list.sort_by_key(order);
        let planned: Vec<(PathBuf, String)> = list
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let path = PathBuf::from(p);
                let name = base(p);
                let new = ops::bulk_name(&name, path.is_dir(), mode, a, b, i, i64::from(start));
                (path, new)
            })
            .collect();
        planned
            .iter()
            .map(|(path, new)| {
                let target = path.with_file_name(new);
                let same_count = planned
                    .iter()
                    .filter(|(q, n)| q.with_file_name(n) == target)
                    .count();
                let taken_outside = target != *path
                    && ops::exists(&target)
                    && !planned.iter().any(|(q, _)| *q == target);
                (
                    path.clone(),
                    new.clone(),
                    ops::valid_name(new) && same_count == 1 && !taken_outside,
                )
            })
            .collect()
    }

    pub fn bulk_preview(
        &self,
        paths: &QString,
        mode: &QString,
        a: &QString,
        b: &QString,
        start: i32,
    ) -> QString {
        let plan = self.bulk_plan(
            paths,
            &mode.to_string(),
            &a.to_string(),
            &b.to_string(),
            start,
        );
        let body: Vec<String> = plan
            .iter()
            .map(|(p, new, ok)| {
                format!(
                    "{{\"from\":{},\"to\":{},\"ok\":{ok},\"same\":{}}}",
                    json(&base(&p.to_string_lossy())),
                    json(new),
                    base(&p.to_string_lossy()) == *new
                )
            })
            .collect();
        QString::from(&format!("[{}]", body.join(",")))
    }

    pub fn bulk_apply(
        mut self: Pin<&mut Self>,
        paths: &QString,
        mode: &QString,
        a: &QString,
        b: &QString,
        start: i32,
    ) -> bool {
        let plan = self.bulk_plan(
            paths,
            &mode.to_string(),
            &a.to_string(),
            &b.to_string(),
            start,
        );
        if plan.iter().any(|(_, _, ok)| !ok) {
            self.as_mut()
                .fail(i18n::tr("Some new names are not valid or already exist"));
            return false;
        }
        let pairs: Vec<(PathBuf, PathBuf)> = plan
            .into_iter()
            .filter(|(p, n, _)| base(&p.to_string_lossy()) != *n)
            .map(|(p, n, _)| (p.clone(), p.with_file_name(n)))
            .collect();
        if pairs.is_empty() {
            return true;
        }
        match ops::rename_many(&pairs) {
            Ok(()) => {
                self.as_mut().push_undo(Undo::Renames(pairs));
                self.as_mut().settle(None, 0);
                self.as_mut().reloaded();
                true
            }
            Err(e) => {
                self.as_mut()
                    .fail(&i18n::trf("Cannot rename: %1", &[&fs::error(&e)]));
                false
            }
        }
    }

    pub fn tasks(&self) -> QString {
        let mut list = Vec::new();
        if self.busy {
            list.push(format!(
                "{{\"label\":{},\"progress\":{}}}",
                json(&self.job.to_string()),
                self.progress
            ));
        }
        for (items, _, mode, _) in &self.queue {
            list.push(format!(
                "{{\"label\":{},\"progress\":-2}}",
                json(&job_label(items, *mode))
            ));
        }
        QString::from(&format!("[{}]", list.join(",")))
    }

    // Cancels task i: the first one stops the operation in progress, the others leave the queue
    pub fn cancel_task(mut self: Pin<&mut Self>, index: i32) {
        if self.busy && index == 0 {
            self.cancel.store(true, Ordering::Relaxed);
        } else {
            let i = index - i32::from(self.busy);
            if let Ok(i) = usize::try_from(i)
                && i < self.queue.len()
            {
                self.as_mut().rust_mut().queue.remove(i);
            }
        }
        self.as_mut().changed();
    }

    pub fn duplicate(self: Pin<&mut Self>, paths: &QString) {
        if self.in_trash {
            return;
        }
        let dir = self.dir.clone();
        self.run_job(paths_of(paths), dir, Mode::Copy, Policy::Both);
    }

    pub fn terminal(&self, path: &QString) {
        let p = path.to_string();
        let dir = if !p.is_empty() && Path::new(&p).is_dir() {
            p
        } else {
            self.dir.clone()
        };
        let Some(program) = crate::tools::terminal() else {
            eprintln!("fili-file: no terminal found (install one or set $TERMINAL)");
            return;
        };
        let child = Command::new(program)
            .current_dir(&dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .process_group(0)
            .spawn();
        if let Ok(mut child) = child {
            std::thread::spawn(move || child.wait());
        }
    }

    pub fn info(&self, paths: &QString) -> QString {
        use std::os::unix::fs::MetadataExt;
        let list = paths_of(paths);
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX));
        let mut rows: Vec<(String, String)> = Vec::new();
        match list.as_slice() {
            [] => {}
            [one] => {
                let p = Path::new(one);
                let Ok(m) = std::fs::symlink_metadata(p) else {
                    return QString::from("[]");
                };
                let target = std::fs::metadata(p).unwrap_or_else(|_| m.clone());
                let is_dir = target.is_dir();
                rows.push((i18n::tr("Name").into(), base(one)));
                rows.push((
                    i18n::tr("Kind").into(),
                    if m.is_symlink() {
                        i18n::tr("Alias").into()
                    } else {
                        icons::kind(&base(one), is_dir)
                    },
                ));
                rows.push((
                    i18n::tr("Size").into(),
                    if is_dir {
                        "…".into()
                    } else {
                        fs::size(m.len())
                    },
                ));
                if m.is_symlink()
                    && let Ok(t) = std::fs::read_link(p)
                {
                    rows.push((
                        i18n::tr("Points to").into(),
                        t.to_string_lossy().into_owned(),
                    ));
                }
                rows.push((
                    i18n::tr("Where").into(),
                    p.parent()
                        .map_or("/".into(), |d| d.to_string_lossy().into_owned()),
                ));
                if let Ok(t) = m.created() {
                    rows.push((
                        i18n::tr("Created").into(),
                        fs::date(
                            t.duration_since(UNIX_EPOCH)
                                .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX)),
                            now,
                        ),
                    ));
                }
                rows.push((i18n::tr("Modified").into(), fs::date(m.mtime(), now)));
                rows.push((
                    i18n::tr("Permissions").into(),
                    format!("{} ({:o})", fs::permissions(m.mode()), m.mode() & 0o777),
                ));
                rows.push((i18n::tr("Owner").into(), fs::owner(m.uid())));
                if target.is_file() {
                    rows.push(("SHA-256".into(), "…".into()));
                }
            }
            many => {
                rows.push((i18n::tr("Name").into(), fs::count(many.len())));
                rows.push((i18n::tr("Size").into(), "…".into()));
                rows.push((
                    i18n::tr("Where").into(),
                    Path::new(&many[0])
                        .parent()
                        .map_or("/".into(), |d| d.to_string_lossy().into_owned()),
                ));
            }
        }
        let body: Vec<String> = rows
            .iter()
            .map(|(k, v)| format!("[{},{}]", json(k), json(v)))
            .collect();
        QString::from(&format!("[{}]", body.join(",")))
    }

    pub fn start_info_hash(self: Pin<&mut Self>, path: &QString) {
        let path = path.to_string();
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let out = Command::new("sha256sum")
                .arg("--")
                .arg(&path)
                .stdin(Stdio::null())
                .stderr(Stdio::null())
                .output();
            let text = out
                .ok()
                .filter(|o| o.status.success())
                .and_then(|o| {
                    String::from_utf8_lossy(&o.stdout)
                        .split_whitespace()
                        .next()
                        .map(String::from)
                })
                .unwrap_or_else(|| "—".into());
            let _ = qt.queue(move |m| m.info_hash(&QString::from(&text)));
        });
    }

    pub fn perm_mode(&self, path: &QString) -> i32 {
        use std::os::unix::fs::MetadataExt;
        match std::fs::symlink_metadata(path.to_string()) {
            Ok(m) if !m.is_symlink() && m.uid() == crate::sys::euid() => {
                i32::try_from(m.mode() & 0o777).unwrap_or(0)
            }
            _ => -1,
        }
    }

    pub fn set_perm(mut self: Pin<&mut Self>, path: &QString, mode: i32) -> QString {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let p = PathBuf::from(path.to_string());
        let result = std::fs::symlink_metadata(&p).and_then(|m| {
            let old = m.mode() & 0o7777;
            let new = (old & !0o777) | (mode.cast_unsigned() & 0o777);
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(new)).map(|()| (old, new))
        });
        match result {
            Ok((old, new)) => {
                self.as_mut().push_undo(Undo::Mode(p, old));
                QString::from(&format!("{} ({:o})", fs::permissions(new), new & 0o777))
            }
            Err(e) => {
                self.as_mut().fail(&i18n::trf(
                    "Cannot change permissions: %1",
                    &[&fs::error(&e)],
                ));
                QString::default()
            }
        }
    }

    // Total size (folders included) computed separately, returned by the signal infoSize
    pub fn start_info_size(self: Pin<&mut Self>, paths: &QString) {
        let list = paths_of(paths);
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let total: u64 = list.iter().map(|p| ops::tree_size(Path::new(p))).sum();
            let text = if total < 1024 {
                fs::size(total)
            } else {
                format!("{} ({})", fs::size(total), i18n::trf("%1 B", &[&total]))
            };
            let _ = qt.queue(move |m| m.info_size(&QString::from(&text)));
        });
    }

    pub fn open_with_list(&self, path: &QString) -> QString {
        let path = path.to_string();
        let list = icons::mime_type(&base(&path))
            .map(|m| apps::for_mime(&m))
            .unwrap_or_default();
        let body: Vec<String> = list
            .iter()
            .map(|a| format!("{{\"id\":{},\"name\":{}}}", json(&a.id), json(&a.name)))
            .collect();
        QString::from(&format!("[{}]", body.join(",")))
    }

    pub fn edit_with_list(&self, path: &QString) -> QString {
        let path = path.to_string();
        let list = icons::mime_type(&base(&path))
            .map(|m| apps::editors_for_mime(&m))
            .unwrap_or_default();
        let body: Vec<String> = list
            .iter()
            .map(|a| format!("{{\"id\":{},\"name\":{}}}", json(&a.id), json(&a.name)))
            .collect();
        QString::from(&format!("[{}]", body.join(",")))
    }

    pub fn open_with_all(&self) -> QString {
        let body: Vec<String> = apps::all()
            .iter()
            .map(|a| format!("{{\"id\":{},\"name\":{}}}", json(&a.id), json(&a.name)))
            .collect();
        QString::from(&format!("[{}]", body.join(",")))
    }

    pub fn open_with_kind(&self, path: &QString) -> QString {
        QString::from(&icons::kind(&base(&path.to_string()), false))
    }

    pub fn open_with_remember(&self, id: &QString, path: &QString, edit: bool) -> bool {
        let Some(mime) = icons::mime_type(&base(&path.to_string())) else {
            return false;
        };
        match apps::set_default(&mime, &id.to_string(), edit) {
            Ok(()) => true,
            Err(e) => {
                eprintln!("fili-file: cannot save the default application: {e}");
                false
            }
        }
    }

    // paired names (program/args) read better than renamed ones
    #[allow(clippy::similar_names)]
    pub fn open_with(&self, id: &QString, path: &QString) {
        let (id, path) = (id.to_string(), path.to_string());
        let Some(app) = apps::desktop(&id) else {
            return;
        };
        let argv = apps::command(&app, &path);
        let Some((program, args)) = argv.split_first() else {
            return;
        };
        let before = crate::window::snapshot();
        spawn_detached(Command::new(program).args(args).current_dir(&self.dir));
        crate::window::raise_existing(&before, &apps::window_names(&app));
    }

    pub fn all_archives(&self, paths: &QString) -> bool {
        let list = paths_of(paths);
        !list.is_empty() && list.iter().all(|p| archive_stem(&base(p)).is_some())
    }

    pub fn extract(self: Pin<&mut Self>, paths: &QString, password: &QString) {
        self.start_archive(paths_of(paths), None, password.to_string());
    }

    pub fn archive_name(&self, paths: &QString) -> QString {
        let items = paths_of(paths);
        QString::from(&match items.as_slice() {
            [one] => {
                let n = base(one);
                match n.rsplit_once('.') {
                    Some((s, _)) if !s.is_empty() && !Path::new(one).is_dir() => s.to_string(),
                    _ => n,
                }
            }
            _ => i18n::tr("Archive").to_string(),
        })
    }

    pub fn compress(
        self: Pin<&mut Self>,
        paths: &QString,
        name: &QString,
        format: &QString,
        level: &QString,
        skip_hidden: bool,
        password: &QString,
    ) {
        let format = match format.to_string().as_str() {
            f @ ("zip" | "7z" | "tar.gz" | "tar.xz" | "tar.zst") => f.to_string(),
            _ => "zip".into(),
        };
        let level = match level.to_string().as_str() {
            l @ ("fast" | "best") => l.to_string(),
            _ => "normal".into(),
        };
        // No path separator in the name
        let name = name.to_string().replace('/', "-").trim().to_string();
        let opts = ArchiveOpts {
            name,
            format,
            level,
            skip_hidden,
        };
        // Seuls zip et 7z chiffrent
        let password = if matches!(opts.format.as_str(), "zip" | "7z") {
            password.to_string()
        } else {
            String::new()
        };
        self.start_archive(paths_of(paths), Some(opts), password);
    }

    // Compression or extraction in the background by fili-archive (-q: no transaction or notification), cancellable;
    // the result can be undone (trash). A password goes through the standard input of the program, never as an argument.
    // one job, its steps read in order
    #[allow(clippy::too_many_lines)]
    fn start_archive(
        mut self: Pin<&mut Self>,
        items: Vec<String>,
        opts: Option<ArchiveOpts>,
        password: String,
    ) {
        let compress = opts.is_some();
        if items.is_empty() {
            return;
        }
        if self.busy {
            return self.fail(i18n::tr("Another operation is in progress"));
        }
        if self.in_trash {
            return self.fail(i18n::tr("Nothing can be created in the Trash"));
        }
        let what = if items.len() == 1 {
            base(&items[0])
        } else {
            fs::count(items.len())
        };
        let label = if compress {
            i18n::trf("Compressing %1", &[&what])
        } else {
            i18n::trf("Extracting %1", &[&what])
        };
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut r = self.as_mut().rust_mut();
            r.busy = true;
            r.progress = -1.0;
            r.job = QString::from(&label);
            r.error = QString::default();
            r.cancel = cancel.clone();
        }
        self.as_mut().changed();
        let dir = PathBuf::from(&self.dir);
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let msg = |name: &str, why: &str| {
                if compress {
                    i18n::trf("Cannot compress “%1”: %2", &[&name, &why])
                } else {
                    i18n::trf("Cannot extract “%1”: %2", &[&name, &why])
                }
            };
            let (mut created, mut error): (Vec<PathBuf>, Option<String>) = (Vec::new(), None);
            // Archives to reopen with a password: (the ones that remain, wrong password)
            let mut ask: Option<(Vec<String>, bool)> = None;
            // Jobs: (arguments of fili-archive, name for the errors, archives remaining from this one on)
            let mut jobs: Vec<(Vec<String>, String, Vec<String>)> = Vec::new();
            let base_args = |sub: &str| -> Vec<String> {
                let mut a: Vec<String> = vec![sub.into(), "-q".into()];
                if !password.is_empty() {
                    a.push("--password-stdin".into());
                }
                a
            };
            if let Some(o) = &opts {
                let name = if o.name.is_empty() || o.name.starts_with('.') {
                    i18n::tr("Archive").to_string()
                } else {
                    o.name.clone()
                };
                let out = ops::unique(&dir, &format!("{name}.{}", o.format), "", false);
                let mut args = base_args("pack");
                // No -f: with -o, fili-archive deduces the format from the extension (with -f it would add its own: x.zip.zip)
                args.extend(["-l", &o.level].map(String::from));
                if o.skip_hidden {
                    args.push("--no-hidden".into());
                }
                args.extend(["-o".into(), out.to_string_lossy().into_owned(), "--".into()]);
                args.extend(items.iter().cloned());
                jobs.push((args, name, Vec::new()));
            } else {
                for (i, item) in items.iter().enumerate() {
                    let name = base(item);
                    if archive_stem(&name).is_none() {
                        continue;
                    }
                    let mut args = base_args("unpack");
                    args.extend([
                        "-o".into(),
                        dir.to_string_lossy().into_owned(),
                        "--".into(),
                        item.clone(),
                    ]);
                    jobs.push((args, name, items[i..].to_vec()));
                }
            }
            for (args, name, remaining) in jobs {
                let child = archive_command()
                    .args(&args)
                    .current_dir(&dir)
                    .stdin(if password.is_empty() {
                        Stdio::null()
                    } else {
                        Stdio::piped()
                    })
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn();
                let mut child = match child {
                    Ok(c) => c,
                    Err(e) => {
                        error = Some(msg(&name, &fs::error(&e)));
                        break;
                    }
                };
                if let Some(mut stdin) = child.stdin.take() {
                    let _ =
                        std::io::Write::write_all(&mut stdin, format!("{password}\n").as_bytes());
                }
                let ok = loop {
                    if cancel.load(Ordering::Relaxed) {
                        let _ = child.kill();
                        let _ = child.wait();
                        // the killed program leaves its hidden work file or folder (".name.PID.part...")
                        let marker = format!(".{}.part", child.id());
                        for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                            let n = e.file_name().to_string_lossy().into_owned();
                            if n.starts_with('.') && n.contains(&marker) {
                                let _ = ops::remove_tree(&e.path());
                            }
                        }
                        break None;
                    }
                    match child.try_wait() {
                        Ok(Some(status)) => break Some(status.success()),
                        Ok(None) => std::thread::sleep(std::time::Duration::from_millis(100)),
                        Err(_) => break Some(false),
                    }
                };
                let (mut out, mut err) = (String::new(), String::new());
                if let Some(mut o) = child.stdout.take() {
                    let _ = std::io::Read::read_to_string(&mut o, &mut out);
                }
                if let Some(mut e) = child.stderr.take() {
                    let _ = std::io::Read::read_to_string(&mut e, &mut err);
                }
                match ok {
                    Some(true) => {
                        created.extend(out.lines().filter(|l| !l.is_empty()).map(PathBuf::from));
                    }
                    Some(false) => {
                        // "fili-archive: cannot extract “x”: the reason"
                        let why = err
                            .lines()
                            .last()
                            .map(|l| l.rsplit(": ").next().unwrap_or("").trim().to_string());
                        let why = why
                            .filter(|w| !w.is_empty())
                            .unwrap_or_else(|| i18n::tr("the tool reported an error").to_string());
                        if !compress
                            && (why.contains("protected by a password") || why == "wrong password")
                        {
                            ask = Some((remaining, why == "wrong password"));
                        } else {
                            error = Some(msg(&name, &why));
                        }
                        break;
                    }
                    None => break,
                }
            }
            let _ = qt.queue(move |mut m| {
                {
                    let mut r = m.as_mut().rust_mut();
                    r.busy = false;
                    r.progress = 0.0;
                    r.job = QString::default();
                    r.error = QString::from(&error.unwrap_or_default());
                }
                if !created.is_empty() {
                    m.as_mut().push_undo(Undo::Created(created));
                }
                m.as_mut().reload_rows();
                m.as_mut().changed();
                m.as_mut().reloaded();
                m.as_mut().next_job();
                if let Some((rest, wrong)) = ask {
                    m.as_mut()
                        .password_needed(&QString::from(&rest.join("\n")), wrong);
                }
            });
        });
    }

    pub fn cancel(self: Pin<&mut Self>) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn trash(mut self: Pin<&mut Self>, paths: &QString, row: i32) -> i32 {
        if self.in_trash {
            self.as_mut()
                .fail(i18n::tr("These items are already in the Trash"));
            return -1;
        }
        self.as_mut().rust_mut().error = QString::default();
        let (mut done, mut error) = (Vec::new(), None);
        for p in paths_of(paths) {
            match ops::trash(Path::new(&p)) {
                Ok(t) => done.push(t),
                Err(e) => {
                    error = Some(i18n::trf(
                        "Cannot move “%1” to the Trash: %2",
                        &[&base(&p), &fs::error(&e)],
                    ));
                    break;
                }
            }
        }
        if !done.is_empty() {
            self.as_mut().push_undo(Undo::Trash(done));
        }
        let row = self.as_mut().settle(None, row);
        if let Some(msg) = error {
            self.as_mut().fail(&msg);
        }
        row
    }

    pub fn put_back(mut self: Pin<&mut Self>, paths: &QString, row: i32) -> i32 {
        self.as_mut().rust_mut().error = QString::default();
        let (mut done, mut error) = (Vec::new(), None);
        for p in paths_of(paths) {
            match ops::restore(Path::new(&p)) {
                Ok(dst) => done.push(dst),
                Err(e) => {
                    error = Some(i18n::trf(
                        "Cannot put back “%1”: %2",
                        &[&base(&p), &fs::error(&e)],
                    ));
                    break;
                }
            }
        }
        if !done.is_empty() {
            self.as_mut().push_undo(Undo::Created(done));
        }
        let row = self.as_mut().settle(None, row);
        if let Some(msg) = error {
            self.as_mut().fail(&msg);
        }
        row
    }

    pub fn empty_trash(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().error = QString::default();
        let result = ops::empty_trash();
        {
            // Nothing left to undo in the trash
            let mut s = shared();
            s.undo.retain(|u| !matches!(u, Undo::Trash(_)));
            self.as_mut().rust_mut().can_undo = !s.undo.is_empty();
        }
        self.as_mut().settle(None, 0);
        if let Err(e) = result {
            self.as_mut()
                .fail(&i18n::trf("Cannot empty the Trash: %1", &[&fs::error(&e)]));
        }
    }

    pub fn rename(mut self: Pin<&mut Self>, path: &QString, name: &QString) -> i32 {
        let (path, name) = (path.to_string(), name.to_string());
        self.as_mut().rust_mut().error = QString::default();
        if self.in_trash {
            self.as_mut()
                .fail(i18n::tr("Items in the Trash cannot be renamed"));
            return -1;
        }
        match ops::rename(Path::new(&path), &name) {
            Ok(dst) => {
                if dst != Path::new(&path) {
                    self.as_mut()
                        .push_undo(Undo::Rename(PathBuf::from(&path), dst.clone()));
                }
                if !self.results.is_empty() {
                    // The result follows its new name (the original folder of the path does not change)
                    let dst = dst.to_string_lossy().into_owned();
                    for e in self
                        .as_mut()
                        .rust_mut()
                        .all
                        .iter_mut()
                        .filter(|e| e.path == path)
                    {
                        e.name = format!(
                            "{}{}",
                            e.name.strip_suffix(&base(&path)).unwrap_or(""),
                            name
                        );
                        e.path.clone_from(&dst);
                    }
                    self.as_mut().reload_rows();
                    self.as_mut().changed();
                    return self
                        .rows
                        .iter()
                        .position(|e| e.path == dst)
                        .map_or(-1, qt_row);
                }
                self.as_mut().settle(Some(&name), 0)
            }
            Err(e) => {
                let msg = match e.kind() {
                    std::io::ErrorKind::AlreadyExists => i18n::trf("“%1” already exists", &[&name]),
                    std::io::ErrorKind::InvalidInput => i18n::tr("This name is not valid").into(),
                    _ => i18n::trf("Cannot rename “%1”: %2", &[&base(&path), &fs::error(&e)]),
                };
                self.as_mut().fail(&msg);
                -1
            }
        }
    }

    pub fn new_folder(self: Pin<&mut Self>) -> i32 {
        self.create(ops::new_folder, |dir, e| {
            i18n::trf("Cannot create a folder in “%1”: %2", &[&dir, &e])
        })
    }

    pub fn new_file(self: Pin<&mut Self>) -> i32 {
        self.create(ops::new_file, |dir, e| {
            i18n::trf("Cannot create a file in “%1”: %2", &[&dir, &e])
        })
    }

    // A new item in the folder shown, under a default name; its row, or -1
    fn create(
        mut self: Pin<&mut Self>,
        make: fn(&Path) -> std::io::Result<PathBuf>,
        failure: fn(String, String) -> String,
    ) -> i32 {
        self.as_mut().rust_mut().error = QString::default();
        if !self.results.is_empty() {
            self.as_mut().fail(i18n::tr("Close the results first"));
            return -1;
        }
        if self.in_trash {
            self.as_mut()
                .fail(i18n::tr("Nothing can be created in the Trash"));
            return -1;
        }
        match make(Path::new(&self.dir)) {
            Ok(p) => {
                self.as_mut().push_undo(Undo::Created(vec![p.clone()]));
                let name = base(&p.to_string_lossy());
                self.as_mut().settle(Some(&name), 0)
            }
            Err(e) => {
                let dir = base(&self.dir);
                self.as_mut().fail(&failure(dir, fs::error(&e)));
                -1
            }
        }
    }

    // paired names read better than renamed ones
    #[allow(clippy::similar_names)]
    pub fn undo(mut self: Pin<&mut Self>) {
        let (u, more) = {
            let mut s = shared();
            (s.undo.pop(), !s.undo.is_empty())
        };
        let Some(u) = u else {
            self.as_mut().rust_mut().can_undo = false;
            self.as_mut().changed();
            return;
        };
        self.as_mut().rust_mut().can_undo = more;
        self.as_mut().rust_mut().error = QString::default();
        let result = match u {
            Undo::Rename(old, new) => {
                if ops::exists(&old) {
                    Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists))
                } else {
                    std::fs::rename(&new, &old)
                }
            }
            Undo::Trash(items) => items
                .iter()
                .rev()
                .try_for_each(|t| ops::restore(&t.trashed).map(|_| ())),
            Undo::Created(paths) => paths.iter().try_for_each(|p| ops::trash(p).map(|_| ())),
            Undo::Moved(pairs) => pairs.iter().rev().try_for_each(|(src, dst)| {
                ops::move_into(dst, src.parent().unwrap_or(Path::new("/")), &mut |_| true)
                    .map(|_| ())
            }),
            Undo::Renames(pairs) => {
                let back: Vec<(PathBuf, PathBuf)> =
                    pairs.into_iter().map(|(old, new)| (new, old)).collect();
                ops::rename_many(&back)
            }
            Undo::Mode(p, mode) => {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&p, std::fs::Permissions::from_mode(mode))
            }
        };
        self.as_mut().settle(None, 0);
        self.as_mut().reloaded();
        if let Err(e) = result {
            self.as_mut()
                .fail(&i18n::trf("Cannot undo: %1", &[&fs::error(&e)]));
        }
    }

    pub fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let Some(e) = self.row(index.row()) else {
            return QVariant::default();
        };
        match role {
            ROLE_NAME => QVariant::from(&QString::from(&e.name)),
            ROLE_PATH => QVariant::from(&QString::from(&e.path)),
            ROLE_DIR => QVariant::from(&e.is_dir),
            ROLE_SIZE => QVariant::from(&QString::from(&if e.is_dir {
                String::from("—")
            } else {
                fs::size(e.size)
            })),
            // No date (the shares of a server are not files): a dash instead of 1970
            ROLE_DATE => QVariant::from(&QString::from(&if e.mtime == 0 {
                String::from("—")
            } else {
                fs::date(e.mtime, self.now)
            })),
            ROLE_ICON => QVariant::from(&QString::from(&if e.is_dir {
                icons::folder()
            } else {
                icons::file(e)
            })),
            ROLE_HIDDEN => QVariant::from(&e.hidden()),
            ROLE_THUMB => {
                QVariant::from(&QString::from(&if icons::is_pdf(e) || icons::is_video(e) {
                    format!("file://{}", thumb_path(e).display())
                } else {
                    String::new()
                }))
            }
            ROLE_THUMB_READY => {
                QVariant::from(&((icons::is_pdf(e) || icons::is_video(e)) && thumb_exists(e)))
            }
            ROLE_VIDEO => QVariant::from(&icons::is_video(e)),
            ROLE_IMAGE => QVariant::from(&icons::is_image(e)),
            ROLE_KIND => QVariant::from(&QString::from(&e.kind)),
            ROLE_CREATED => QVariant::from(&QString::from(&fs::date(e.created, self.now))),
            ROLE_PERMS => QVariant::from(&QString::from(&fs::permissions(e.mode))),
            ROLE_OWNER => QVariant::from(&QString::from(&fs::owner(e.uid))),
            _ => QVariant::default(),
        }
    }

    pub fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        let mut roles = QHash::<QHashPair_i32_QByteArray>::default();
        for (role, name) in [
            (ROLE_NAME, "name"),
            (ROLE_PATH, "path"),
            (ROLE_DIR, "isDir"),
            (ROLE_SIZE, "size"),
            (ROLE_DATE, "modified"),
            (ROLE_ICON, "icon"),
            (ROLE_HIDDEN, "hidden"),
            (ROLE_THUMB, "thumb"),
            (ROLE_THUMB_READY, "thumbReady"),
            (ROLE_IMAGE, "isImage"),
            (ROLE_VIDEO, "isVideo"),
            (ROLE_KIND, "kind"),
            (ROLE_CREATED, "created"),
            (ROLE_PERMS, "perms"),
            (ROLE_OWNER, "owner"),
        ] {
            roles.insert(role, QByteArray::from(name));
        }
        roles
    }

    pub fn row_count(&self, _parent: &QModelIndex) -> i32 {
        qt_row(self.rows.len())
    }
}

impl cxx_qt::Initialize for FolderModel {
    fn initialize(mut self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        let cfg = crate::config::load();
        {
            let mut m = self.as_mut();
            let r = m.as_mut().rust_mut().get_mut();
            // Hidden files: the user's last choice (Ctrl+H) takes precedence over the setting
            r.show_hidden = match ui_get(
                &std::fs::read_to_string(ui_file()).unwrap_or_default(),
                "hidden",
            )
            .as_str()
            {
                "1" => true,
                "0" => false,
                _ => cfg.show_hidden,
            };
            r.sort_key = cfg.sort;
            r.sort_desc = cfg.sort_desc;
        }
        self.as_mut().rust_mut().pick_filter = -1;
        self.as_mut().rust_mut().watcher = Watcher::new(move || {
            let _ = qt.queue(qobject::FolderModel::live_reload);
        });
    }
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_secs()).unwrap_or(i64::MAX))
}

// Disk Usage: the tree of the last scan, and the progress of the one running
#[derive(Default)]
pub struct DiskUsageRust {
    root: QString,
    scanning: bool,
    files: i32,
    bytes: QString,
    regenerable: QString,
    rev: i32,
    tree: Option<crate::usage::Node>,
    job: Option<Arc<crate::usage::Progress>>,
}

// QML invokables: cxx-qt exposes them as methods of the object, used or not
impl qobject::DiskUsage {
    fn scan(mut self: Pin<&mut Self>, path: &QString) {
        self.as_mut().cancel();
        let root = PathBuf::from(path.to_string());
        let job = Arc::new(crate::usage::Progress::default());
        {
            let mut r = self.as_mut().rust_mut();
            r.root = path.clone();
            r.scanning = true;
            r.tree = None;
            r.files = 0;
            r.bytes = QString::default();
            r.regenerable = QString::default();
            r.rev += 1;
            r.job = Some(job.clone());
        }
        self.as_mut().usage_changed();
        // Progress four times a second, while the scan runs
        let (tick, qt) = (job.clone(), self.qt_thread());
        std::thread::spawn(move || {
            while !tick.done.load(Ordering::Relaxed) && !tick.stop.load(Ordering::Relaxed) {
                std::thread::sleep(std::time::Duration::from_millis(250));
                let (files, bytes) = (
                    tick.files.load(Ordering::Relaxed),
                    tick.bytes.load(Ordering::Relaxed),
                );
                let same = tick.clone();
                let _ = qt.queue(move |mut m| {
                    if m.job.as_ref().is_some_and(|j| Arc::ptr_eq(j, &same)) {
                        let mut r = m.as_mut().rust_mut();
                        r.files = i32::try_from(files).unwrap_or(i32::MAX);
                        r.bytes = QString::from(&fs::size(bytes));
                        m.as_mut().usage_changed();
                    }
                });
            }
        });
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let tree = crate::usage::scan(&root, &job);
            job.done.store(true, Ordering::Relaxed);
            let _ = qt.queue(move |mut m| {
                if !m.job.as_ref().is_some_and(|j| Arc::ptr_eq(j, &job)) {
                    return;
                }
                let mut r = m.as_mut().rust_mut();
                r.files = i32::try_from(tree.files).unwrap_or(i32::MAX);
                r.bytes = QString::from(&fs::size(tree.size));
                r.regenerable = QString::from(&fs::size(crate::usage::regenerable_total(&tree)));
                r.tree = Some(tree);
                r.scanning = false;
                r.job = None;
                r.rev += 1;
                m.as_mut().usage_changed();
            });
        });
    }

    fn cancel(mut self: Pin<&mut Self>) {
        let Some(job) = self.as_mut().rust_mut().job.take() else {
            return;
        };
        job.stop.store(true, Ordering::Relaxed);
        self.as_mut().rust_mut().scanning = false;
        self.as_mut().usage_changed();
    }

    fn level(&self, rel: &QString, w: f64, h: f64) -> QString {
        match &self.tree {
            Some(t) => QString::from(&crate::usage::level_json(
                t,
                &rel.to_string(),
                w,
                h,
                120,
                fs::size,
            )),
            None => QString::from("[]"),
        }
    }

    fn item(&self, rel: &QString) -> QString {
        let Some(n) = self.tree.as_ref().and_then(|t| t.find(&rel.to_string())) else {
            return QString::from("{}");
        };
        QString::from(&format!(
            "{{\"name\":{},\"size\":{},\"sizeText\":{},\"files\":{},\"dir\":{},\"regen\":{},\"kind\":\"{}\",\"regenBytes\":{},\"regenText\":{}}}",
            crate::config::json_str(&n.name),
            n.size,
            crate::config::json_str(&fs::size(n.size)),
            n.files,
            n.dir,
            n.regen,
            n.kind().name(),
            crate::usage::regenerable_total(n),
            crate::config::json_str(&fs::size(crate::usage::regenerable_total(n)))
        ))
    }

    fn forget(mut self: Pin<&mut Self>, rel: &QString) {
        let rel = rel.to_string();
        let mut r = self.as_mut().rust_mut();
        let Some(t) = r.tree.as_mut() else { return };
        if !t.remove(&rel) {
            return;
        }
        let (files, size, regen) = (t.files, t.size, crate::usage::regenerable_total(t));
        r.files = i32::try_from(files).unwrap_or(i32::MAX);
        r.bytes = QString::from(&fs::size(size));
        r.regenerable = QString::from(&fs::size(regen));
        r.rev += 1;
        self.as_mut().usage_changed();
    }
}

#[derive(Default)]
pub struct FiliRust {
    light: bool,
    accent: QString,
    settings_rev: i32,
    key_nav: bool,
}

static SPARE_LISTENER: std::sync::Mutex<Option<std::os::unix::net::UnixListener>> =
    std::sync::Mutex::new(None);

// The spare's socket, taken before Qt starts (main.rs), served once the objects exist
pub fn set_spare_listener(l: std::os::unix::net::UnixListener) {
    if let Ok(mut s) = SPARE_LISTENER.lock() {
        *s = Some(l);
    }
}

fn view_file() -> PathBuf {
    crate::state::file("view")
}

pub(crate) fn ui_file() -> PathBuf {
    crate::state::file("ui")
}

// State file "key=value" (one per line): reading of a key
pub(crate) fn ui_get(text: &str, key: &str) -> String {
    text.lines()
        .find_map(|l| {
            l.split_once('=')
                .filter(|(k, _)| *k == key)
                .map(|(_, v)| v.trim().to_string())
        })
        .unwrap_or_default()
}

// The same text with the key set (or removed if the value is empty); keys and values without a line break or "=" in the key
fn ui_set(text: &str, key: &str, value: &str) -> String {
    let clean = |s: &str| s.replace(['\n', '\r'], " ");
    let (key, value) = (clean(key).replace('=', "-"), clean(value));
    let mut lines: Vec<String> = text
        .lines()
        .filter(|l| l.split_once('=').is_none_or(|(k, _)| k != key))
        .map(String::from)
        .collect();
    if !value.trim().is_empty() {
        lines.push(format!("{key}={}", value.trim()));
    }
    lines.sort();
    if lines.is_empty() {
        String::new()
    } else {
        lines.join("\n") + "\n"
    }
}

// Writes a key of the interface state (empty: removes it)
pub(crate) fn ui_store(key: &str, value: &str) {
    let file = ui_file();
    let text = ui_set(
        &std::fs::read_to_string(&file).unwrap_or_default(),
        key,
        value,
    );
    if let Some(dir) = file.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::write(file, text);
}

fn columns_file() -> PathBuf {
    crate::state::file("columns")
}

// QML invokables: cxx-qt exposes them as methods of the object, used or not
#[expect(clippy::unused_self)]
impl qobject::Fili {
    pub fn theme_json(&self) -> QString {
        QString::from(&crate::config::theme_json())
    }
}

// State of fili-theme ("light" or "dark"), like FiliTheme.qml of the fili-shell
fn theme_file() -> PathBuf {
    let state = env::var("XDG_STATE_HOME").unwrap_or_else(|_| format!("{}/.local/state", home()));
    PathBuf::from(state).join("filigrane/theme")
}

// Light mode: Filigrane's state file when there is one, else the desktop's color scheme (settings portal), else dark
fn read_light() -> bool {
    match std::fs::read_to_string(theme_file()) {
        Ok(t) => t.trim() == "light",
        Err(_) => crate::appearance::prefers_light().unwrap_or(false),
    }
}

// Accent color (name), "default" by default
fn read_accent() -> String {
    std::fs::read_to_string(theme_file().with_file_name("accent"))
        .map_or_else(|_| "default".into(), |t| t.trim().to_string())
}

impl cxx_qt::Initialize for Fili {
    // startup wiring, read in order
    #[allow(clippy::too_many_lines)]
    fn initialize(mut self: Pin<&mut Self>) {
        self.as_mut().rust_mut().light = read_light();
        self.as_mut().rust_mut().accent = QString::from(&read_accent());
        // A spare waits for its claim; the services below start then (a hidden spare must not look like an open window
        // to `fili-file ctl`, nor scan the network)
        if crate::spare::is_spare() {
            if let Some(listener) = SPARE_LISTENER.lock().ok().and_then(|mut l| l.take()) {
                let qt = self.qt_thread();
                crate::spare::serve(listener, move || {
                    let _ = qt.queue(|mut f| {
                        f.as_mut().start_services();
                        f.as_mut().claimed();
                    });
                });
            }
        } else {
            self.as_mut().start_services();
        }
        // Mounts: /proc/self/mountinfo signals each change with POLLPRI
        let mounts = self.qt_thread();
        std::thread::spawn(move || {
            use std::{
                io::{Read, Seek},
                os::fd::AsFd,
            };
            let Ok(mut file) = std::fs::File::open("/proc/self/mountinfo") else {
                return;
            };
            // The change is acknowledged by a full read of the same descriptor
            let mut table = String::new();
            let mut ack = |file: &mut std::fs::File| {
                table.clear();
                let _ = file.rewind();
                let _ = file.read_to_string(&mut table);
            };
            ack(&mut file);
            loop {
                if crate::sys::wait_for(file.as_fd(), libc::POLLPRI, -1).is_err() {
                    return;
                }
                // Let a burst of mounts finish, then read the table again (the change is acknowledged by the read)
                std::thread::sleep(std::time::Duration::from_millis(300));
                ack(&mut file);
                if mounts.queue(|mut f| f.as_mut().places_changed()).is_err() {
                    return;
                }
            }
        });
        // Plugging and unplugging of devices (MTP phone...): udev rewrites its /run/udev/data database; inotify, no wake-up at rest
        let devices = self.qt_thread();
        std::thread::spawn(move || {
            use std::{io::Read, os::fd::AsFd};
            let mask = libc::IN_CREATE | libc::IN_MOVED_TO | libc::IN_DELETE | libc::IN_MOVED_FROM;
            let Some(mut events) =
                crate::sys::inotify(std::path::Path::new("/run/udev/data"), mask)
            else {
                return;
            };
            let mut buf = [0u8; 4096];
            // Only USB devices (c189:…) and disks (b…) count: neither a battery nor a keyboard refreshes the sidebar
            let relevant = |buf: &[u8], n: usize| {
                let (mut i, mut any) = (0, false);
                while i + 16 <= n {
                    let len = buf[i + 12..i + 16]
                        .try_into()
                        .map_or(n, |b| usize::try_from(u32::from_ne_bytes(b)).unwrap_or(n));
                    let name = &buf[i + 16..(i + 16 + len).min(n)];
                    any |= name.starts_with(b"c189:") || name.starts_with(b"b");
                    i += 16 + len;
                }
                any
            };
            loop {
                let n = match events.read(&mut buf) {
                    Ok(n) if n > 0 => n,
                    _ => return,
                };
                let mut hit = relevant(&buf, n);
                // Burst of events (a plug-in writes several): wait for calm, then read the locations again
                while crate::sys::wait_for(events.as_fd(), libc::POLLIN, 600).unwrap_or(false) {
                    if let Ok(n) = events.read(&mut buf)
                        && n > 0
                    {
                        hit |= relevant(&buf, n);
                    }
                }
                if hit && devices.queue(|mut f| f.as_mut().places_changed()).is_err() {
                    return;
                }
            }
        });
        // Without Filigrane's state file, follow the desktop's color scheme (settings portal signal, blocking thread)
        if !theme_file().exists() {
            let qt = self.qt_thread();
            std::thread::spawn(move || {
                crate::appearance::watch(|light| {
                    let _ = qt.queue(move |mut f| {
                        if f.light != light {
                            f.as_mut().rust_mut().light = light;
                            f.as_mut().theme_changed();
                        }
                    });
                });
            });
        }
        // Follow the settings directory (~/.config/filigrane: fili-file.toml, theme.toml written by `fili-theme font|header`
        // or by hand): same thread model as below
        let qt = self.qt_thread();
        if let Some(dir) = crate::config::path().parent() {
            fili_ui::watch::watch_dir(
                dir,
                move || {
                    qt.queue(move |mut f| {
                        let rev = f.settings_rev.wrapping_add(1);
                        f.as_mut().rust_mut().settings_rev = rev;
                        f.as_mut().theme_changed();
                    })
                    .is_ok()
                },
                |why| crate::logs::push(crate::logs::ERROR, "watch", &why),
            );
        }
        // Follow the state directory (inotify, thread blocked on read: no wake-up while nothing changes)
        let qt = self.qt_thread();
        let file = theme_file();
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
            fili_ui::watch::watch_dir(
                dir,
                move || {
                    let light = read_light();
                    let accent = read_accent();
                    qt.queue(move |mut f| {
                        if f.light != light || f.accent.to_string() != accent {
                            f.as_mut().rust_mut().light = light;
                            f.as_mut().rust_mut().accent = QString::from(&accent);
                            f.as_mut().theme_changed();
                        }
                    })
                    .is_ok()
                },
                |why| crate::logs::push(crate::logs::ERROR, "watch", &why),
            );
        }
    }
}

// QML invokables: cxx-qt calls them on the object, many do not read it
#[expect(clippy::unused_self)]
impl Fili {
    // Commands of the assistant and network discovery: started with the window (at once, or when a spare is claimed)
    fn start_services(self: Pin<&mut Self>) {
        // Commands of the assistant (not in the file chooser; FILI_PICKER_CTL=1 serves them there too, for the
        // headless tests of the picker)
        if pick::get().is_none() || std::env::var_os("FILI_PICKER_CTL").is_some_and(|v| v == "1") {
            let cmd = self.qt_thread();
            crate::context::serve(move |id, verb, arg, body| {
                let _ = cmd.queue(move |mut f| {
                    f.as_mut().command(
                        id,
                        &QString::from(&verb),
                        &QString::from(&arg),
                        &QString::from(&body),
                    );
                });
            });
        }
        // Servers announced on the network (mDNS): a scan at start and every two minutes while the window lives, the
        // sidebar is told when the list changes. Not in the file chooser, which has no use for them.
        if pick::get().is_none() {
            let found = self.qt_thread();
            std::thread::spawn(move || {
                loop {
                    if discover::refresh()
                        && found.queue(|mut f| f.as_mut().places_changed()).is_err()
                    {
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_secs(120));
                }
            });
        }
    }

    pub fn is_spare(&self) -> bool {
        crate::spare::is_spare()
    }

    // Mounts or unmounts in the background (udisksctl): the QML is told by mounted / volumeError, then placesChanged
    pub fn mount_volume(self: Pin<&mut Self>, dev: &QString) {
        let dev = dev.to_string();
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let r = volumes::mount(&dev);
            let _ = qt.queue(move |mut f| match r {
                Ok(path) => {
                    f.as_mut().places_changed();
                    f.as_mut().mounted(&QString::from(&path));
                }
                Err(e) => {
                    let msg = i18n::trf("Cannot mount “%1”: %2", &[&dev, &e]);
                    f.as_mut().volume_error(&QString::from(&msg));
                }
            });
        });
    }

    pub fn share_protocols(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let json = share_run(&["protocols", "--apps"]);
            let _ = qt.queue(move |mut f| f.as_mut().share_protocols_ready(&QString::from(&json)));
        });
    }

    // `tag` identifies the requester (Share…, Nearby and its scan round): the answer carries it
    pub fn share_peers(self: Pin<&mut Self>, proto: &QString, tag: &QString) {
        let (proto, tag) = (proto.to_string(), tag.to_string());
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let json = share_run(&["peers", &proto]);
            let _ = qt.queue(move |mut f| {
                f.as_mut().share_peers_ready(
                    &QString::from(&proto),
                    &QString::from(&tag),
                    &QString::from(&json),
                );
            });
        });
    }

    pub fn share_pick(&self, proto: &QString, id: &QString, name: &QString) {
        spawn_detached(Command::new(bin("fili-share")).args([
            "send",
            &proto.to_string(),
            &id.to_string(),
            &name.to_string(),
        ]));
    }

    pub fn receive_info(self: Pin<&mut Self>) {
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let info = share_run(&["receive-info"]);
            let received = share_run(&["received", "15"]);
            let _ = qt.queue(move |mut f| {
                f.as_mut()
                    .receive_info_ready(&QString::from(&info), &QString::from(&received));
            });
        });
    }

    pub fn receive_set(self: Pin<&mut Self>, proto: &QString, on: bool) {
        let proto = proto.to_string();
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let _ = Command::new(bin("fili-share"))
                .args(["receive", &proto, if on { "on" } else { "off" }])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
            let info = share_run(&["receive-info"]);
            let received = share_run(&["received", "15"]);
            let _ = qt.queue(move |mut f| {
                f.as_mut()
                    .receive_info_ready(&QString::from(&info), &QString::from(&received));
            });
        });
    }

    pub fn share_send(&self, proto: &QString, id: &QString, name: &QString, paths: &QString) {
        let mut args = vec![
            "send-files".to_string(),
            proto.to_string(),
            id.to_string(),
            name.to_string(),
        ];
        args.extend(paths_of(paths));
        spawn_detached(Command::new(bin("fili-share")).args(args));
    }

    pub fn print_files(&self, paths: &QString) -> i32 {
        let files = crate::print::printable(&paths.to_string());
        if files.is_empty() {
            return 0;
        }
        match crate::print::print(&files) {
            Ok(()) => qt_row(files.len()),
            Err(e) => {
                crate::logs::push(crate::logs::WARN, "print", &e.to_string());
                0
            }
        }
    }

    pub fn connect_server(
        self: Pin<&mut Self>,
        uri: &QString,
        user: &QString,
        password: &QString,
        remember: bool,
    ) {
        let (uri, user, password) = (uri.to_string(), user.to_string(), password.to_string());
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let r = volumes::connect_with(&uri, &user, &password, remember);
            let _ = qt.queue(move |mut f| match r {
                Ok(path) => {
                    f.as_mut().places_changed();
                    f.as_mut().mounted(&QString::from(&path));
                }
                Err(e) => {
                    // Without a password of our own, a refusal means "ask the user"
                    if password.is_empty() && auth_refused(&e) {
                        f.as_mut().credentials_needed(&QString::from(&uri));
                    } else {
                        let msg = i18n::trf("Cannot connect to “%1”: %2", &[&uri, &e]);
                        f.as_mut().volume_error(&QString::from(&msg));
                    }
                }
            });
        });
    }

    pub fn list_shares(self: Pin<&mut Self>, uri: &QString, name: &QString) {
        let (uri, name) = (uri.to_string(), name.to_string());
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let r = volumes::list_shares_of(&uri);
            let _ = qt.queue(move |mut f| match r {
                Ok(names) if !names.is_empty() => {
                    f.as_mut().shares_listed(
                        &QString::from(&volumes::server_uri(&uri)),
                        &QString::from(&name),
                        &QString::from(&names.join("\n")),
                    );
                }
                Ok(_) => f.as_mut().credentials_needed(&QString::from(&uri)),
                Err(e) if auth_refused(&e) => f.as_mut().credentials_needed(&QString::from(&uri)),
                Err(e) => {
                    let msg = i18n::trf("Cannot connect to “%1”: %2", &[&uri, &e]);
                    f.as_mut().volume_error(&QString::from(&msg));
                }
            });
        });
    }

    pub fn reconnect(self: Pin<&mut Self>, path: &QString) -> bool {
        let path = path.to_string();
        let Some(uri) = volumes::unmounted_share_uri(&path) else {
            return false;
        };
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let r = volumes::connect_with(&uri, "", "", false);
            let _ = qt.queue(move |mut f| match r {
                Ok(_) => {
                    f.as_mut().places_changed();
                    f.as_mut().reconnected(&QString::from(&path));
                }
                Err(e) if auth_refused(&e) => f.as_mut().credentials_needed(&QString::from(&uri)),
                Err(e) => {
                    let msg = i18n::trf("Cannot connect to “%1”: %2", &[&uri, &e]);
                    f.as_mut().volume_error(&QString::from(&msg));
                }
            });
        });
        true
    }

    pub fn unmount_volume(self: Pin<&mut Self>, dev: &QString) {
        let dev = dev.to_string();
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let r = volumes::unmount(&dev);
            let _ = qt.queue(move |mut f| match r {
                Ok(()) => f.as_mut().places_changed(),
                Err(e) => {
                    let msg = i18n::trf("Cannot eject “%1”: %2", &[&dev, &e]);
                    f.as_mut().volume_error(&QString::from(&msg));
                }
            });
        });
    }

    pub fn pick_kind(&self) -> QString {
        QString::from(pick::get().map_or("", |p| p.kind.as_str()))
    }

    pub fn has_tool(&self, name: &QString) -> bool {
        match name.to_string().as_str() {
            "fili-archive" => crate::tools::archive_available(),
            other => crate::tools::available(other),
        }
    }

    pub fn window_control(&self) -> bool {
        crate::window::available()
    }

    // Toolbar buttons close / window: the last choice made in the menu takes precedence over the setting
    pub fn window_state(&self) -> QString {
        QString::from(&crate::window::state())
    }

    // Header of the window (toolbar): false = headless (settings and --no-header, see config::header)
    pub fn header(&self) -> bool {
        crate::config::window_part("header", &crate::spare::args())
    }

    // Footer (status bar): false = hidden until it has something to say (settings and --no-footer)
    pub fn footer(&self) -> bool {
        crate::config::window_part("footer", &crate::spare::args())
    }

    pub fn window_buttons(&self) -> bool {
        match ui_get(
            &std::fs::read_to_string(ui_file()).unwrap_or_default(),
            "window_buttons",
        )
        .as_str()
        {
            "1" => true,
            "0" => false,
            _ => crate::config::load().window_buttons,
        }
    }

    pub fn set_window_buttons(&self, on: bool) {
        ui_store("window_buttons", if on { "1" } else { "0" });
    }

    pub fn window_action(&self, name: &QString) -> bool {
        crate::window::run(&name.to_string())
    }

    pub fn pick_title(&self) -> QString {
        QString::from(pick::get().map_or("", |p| p.title.as_str()))
    }

    pub fn pick_name(&self) -> QString {
        QString::from(pick::get().map_or("", |p| p.name.as_str()))
    }

    pub fn pick_accept(&self) -> QString {
        QString::from(pick::get().map_or("", |p| p.accept.as_str()))
    }

    pub fn pick_multiple(&self) -> bool {
        pick::get().is_some_and(|p| p.multiple)
    }

    pub fn pick_directory(&self) -> bool {
        pick::get().is_some_and(|p| p.directory)
    }

    pub fn pick_filters(&self) -> QString {
        let names: Vec<String> = pick::get()
            .map(|p| p.filters.iter().map(|f| json(&f.name)).collect())
            .unwrap_or_default();
        QString::from(&format!("[{}]", names.join(",")))
    }

    // The chooser opens on "all files" (-1), never on the filter requested by the application: it would hide files
    pub fn pick_filter(&self) -> i32 {
        -1
    }

    pub fn pick_finish(&self, paths: &QString, filter: i32) {
        if let Some(p) = pick::get() {
            let _ = std::fs::write(&p.out, format!("# filter {filter}\n{paths}\n"));
        }
        std::process::exit(0);
    }

    pub fn columns(&self) -> QString {
        let text = std::fs::read_to_string(columns_file()).unwrap_or_default();
        let default = crate::config::load()
            .columns
            .unwrap_or_else(|| "size,modified".into());
        QString::from(if text.trim().is_empty() {
            default.as_str()
        } else {
            text.trim()
        })
    }

    pub fn set_columns(&self, keys: &QString) {
        let file = columns_file();
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(file, keys.to_string());
    }

    pub fn ui_state(&self, key: &QString) -> QString {
        QString::from(&ui_get(
            &std::fs::read_to_string(ui_file()).unwrap_or_default(),
            &key.to_string(),
        ))
    }

    pub fn set_ui_state(&self, key: &QString, value: &QString) {
        ui_store(&key.to_string(), &value.to_string());
    }

    pub fn view_mode(&self) -> QString {
        let text = std::fs::read_to_string(view_file()).unwrap_or_default();
        let text = if text.trim().is_empty() {
            crate::config::load().view.unwrap_or_default()
        } else {
            text
        };
        QString::from(match text.trim() {
            "grid" => "grid",
            "columns" => "columns",
            _ => "list",
        })
    }

    pub fn set_view_mode(&self, mode: &QString) {
        let file = view_file();
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(file, mode.to_string());
    }

    pub fn path_exists(&self, path: &QString) -> bool {
        ops::exists(Path::new(&path.to_string()))
    }

    pub fn preview_shown(&self) -> bool {
        crate::state::file("preview").exists()
    }

    pub fn set_preview_shown(&self, on: bool) {
        let f = crate::state::file("preview");
        if on {
            if let Some(dir) = f.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(f, "1");
        } else {
            let _ = std::fs::remove_file(f);
        }
    }

    pub fn preview_info(&self, path: &QString) -> QString {
        QString::from(&preview(&path.to_string()))
    }

    pub fn quick_look_content(&self, path: &QString) -> QString {
        QString::from(&quick_look(&path.to_string()))
    }

    pub fn pick_cancel(&self) {
        std::process::exit(1);
    }

    pub fn add_favorite(mut self: Pin<&mut Self>, path: &QString) {
        let p = normalize(&path.to_string(), "/")
            .to_string_lossy()
            .into_owned();
        let mut list = bookmarks();
        if !Path::new(&p).is_dir()
            || default_favorites().iter().any(|(d, _)| *d == p)
            || list.iter().any(|(b, _)| *b == p)
        {
            return;
        }
        list.push((p, String::new()));
        if write_bookmarks(&list).is_ok() {
            self.as_mut().places_changed();
        }
    }

    pub fn remove_favorite(mut self: Pin<&mut Self>, path: &QString) {
        let p = path.to_string();
        let list: Vec<(String, String)> =
            bookmarks().into_iter().filter(|(b, _)| *b != p).collect();
        if write_bookmarks(&list).is_ok() {
            self.as_mut().places_changed();
        }
    }

    pub fn set_folder_icon(mut self: Pin<&mut Self>, path: &QString, icon: &QString) {
        let (p, icon) = (path.to_string(), icon.to_string());
        if p.is_empty() {
            return;
        }
        let mut list: Vec<(String, String)> = favorite_icon_choices()
            .into_iter()
            .filter(|(b, _)| *b != p)
            .collect();
        if is_icon_name(&icon) {
            list.push((p, icon));
        }
        let text = list.iter().fold(String::new(), |mut out, (p, i)| {
            let _ = writeln!(out, "{p}\t{i}");
            out
        });
        let file = favorite_icon_file();
        if file
            .parent()
            .is_none_or(|d| std::fs::create_dir_all(d).is_ok())
            && std::fs::write(&file, text).is_ok()
        {
            self.as_mut().places_changed();
        }
    }

    pub fn chosen_folder_icon(&self, path: &QString) -> QString {
        QString::from(
            &chosen_kit_icon(&path.to_string(), &favorite_icon_choices()).unwrap_or_default(),
        )
    }

    pub fn folder_icon(&self, path: &QString) -> QString {
        let p = path.to_string();
        if let Some(icon) = chosen_kit_icon(&p, &favorite_icon_choices()) {
            return QString::from(&icon);
        }
        let own = if p == home() {
            "user"
        } else if p == "/" {
            "monitor"
        } else if Path::new(&p) == ops::trash_files() {
            "trash"
        } else {
            xdg_dirs()
                .iter()
                .find(|(d, _)| *d == p)
                .map_or("folder", |(_, i)| kit_icon_of(i))
        };
        QString::from(own)
    }

    pub fn move_favorite(self: Pin<&mut Self>, path: &QString, delta: i32) -> bool {
        self.rearrange_favorites(|paths| shift_path(paths, &path.to_string(), delta))
    }

    pub fn move_favorite_to(self: Pin<&mut Self>, path: &QString, index: i32) -> bool {
        self.rearrange_favorites(|paths| place_path(paths, &path.to_string(), index))
    }

    // Applies `change` to the favorites in their current order and keeps the result as the order of the section
    fn rearrange_favorites(
        mut self: Pin<&mut Self>,
        change: impl FnOnce(&mut Vec<String>) -> bool,
    ) -> bool {
        let mut paths: Vec<String> = favorite_items().into_iter().map(|(_, p, _, _)| p).collect();
        if !change(&mut paths) {
            return false;
        }
        let file = favorites_order_file();
        let written = file
            .parent()
            .is_none_or(|d| std::fs::create_dir_all(d).is_ok())
            && std::fs::write(&file, paths.join("\n") + "\n").is_ok();
        if written {
            self.as_mut().places_changed();
        }
        written
    }

    pub fn open_window(&self, path: &QString) {
        let Ok(exe) = env::current_exe() else { return };
        spawn_detached(Command::new(exe).arg(path.to_string()).current_dir("/"));
    }

    pub fn forget_visit(mut self: Pin<&mut Self>, path: &QString) {
        visits::forget(&path.to_string());
        self.as_mut().places_changed();
    }

    pub fn trash_path(&self) -> QString {
        QString::from(&ops::trash_files().to_string_lossy().into_owned())
    }

    pub fn trash_full(&self) -> bool {
        !ops::trash_is_empty()
    }

    pub fn pinned_tabs(&self) -> QString {
        let text = std::fs::read_to_string(crate::state::file("pinned-tabs")).unwrap_or_default();
        // A folder gone since (unmounted share, deleted) is not reopened
        let paths: Vec<&str> = text
            .lines()
            .map(str::trim)
            .filter(|l| l.starts_with('/') && Path::new(l).is_dir())
            .collect();
        QString::from(paths.join("\n").as_str())
    }

    pub fn set_pinned_tabs(&self, paths: &QString) {
        let file = crate::state::file("pinned-tabs");
        let text = paths.to_string();
        if text.trim().is_empty() {
            let _ = std::fs::remove_file(file);
            return;
        }
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(file, text + "\n");
    }

    pub fn is_favorite(&self, path: &QString) -> bool {
        let p = path.to_string();
        default_favorites().iter().any(|(d, _)| *d == p) || bookmarks().iter().any(|(b, _)| *b == p)
    }

    pub fn path_suggest(&self, text: &QString) -> QString {
        let list: Vec<String> = suggest(&text.to_string(), 40)
            .into_iter()
            .map(|(name, path, dir)| {
                format!(
                    "{{\"name\":{},\"path\":{},\"dir\":{dir}}}",
                    json(&name),
                    json(&path)
                )
            })
            .collect();
        QString::from(&format!("[{}]", list.join(",")))
    }

    // Wayland clipboard through wl-copy (which stays in the background as long as the text is the selection)
    pub fn copy_text(&self, text: &QString) {
        let text = text.to_string();
        let child = Command::new("wl-copy")
            .arg("--")
            .arg(text)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        if let Ok(mut child) = child {
            std::thread::spawn(move || child.wait());
        }
    }

    pub fn logs(&self, since: i32) -> QString {
        let (seq, entries) = crate::logs::since(u64::try_from(since).unwrap_or(0));
        QString::from(&serde_json::json!({ "seq": seq, "entries": entries }).to_string())
    }

    pub fn log_file(&self) -> QString {
        QString::from(&crate::logs::path().display().to_string())
    }

    pub fn clear_logs(&self) {
        crate::logs::clear();
    }

    pub fn open_path(&self, path: &QString) {
        let child = Command::new("xdg-open")
            .arg(path.to_string())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        if let Ok(mut child) = child {
            std::thread::spawn(move || child.wait());
        }
    }

    pub fn ask_lia(&self) {
        let child = Command::new("fili-ai")
            .arg("here")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        if let Ok(mut child) = child {
            std::thread::spawn(move || child.wait());
        }
    }

    pub fn report_problem(&self, text: &QString) -> QString {
        let said = text.to_string();
        let message = if said.trim().is_empty() {
            "Problem reported from the Debug panel".to_string()
        } else {
            said
        };
        QString::from(&crate::logs::incident("manual", &message, true).unwrap_or_default())
    }

    pub fn tint(&self, url: &QString, accent: &QString, light: bool) -> QString {
        QString::from(icons::tint(&url.to_string(), &accent.to_string(), light))
    }

    pub fn about_rows(&self) -> QString {
        let rows = crate::about::rows();
        QString::from(format!(
            "[{}]",
            rows.iter()
                .map(|(k, v)| format!("[{k:?},{v:?}]"))
                .collect::<Vec<_>>()
                .join(",")
        ))
    }

    pub fn about_folder(&self, light: bool) -> QString {
        QString::from(icons::tint(&icons::folder(), "default", light))
    }

    pub fn about_logo(&self, light: bool) -> QString {
        QString::from(crate::about::logo(light))
    }

    pub fn name_of(&self, path: &QString) -> QString {
        QString::from(volumes::display_name(&path.to_string()))
    }

    pub fn mount_root(&self, path: &QString) -> QString {
        QString::from(volumes::gvfs_root(&path.to_string()))
    }

    pub fn tr(&self, text: &QString) -> QString {
        QString::from(i18n::tr(&text.to_string()))
    }

    pub fn list_folder(
        &self,
        path: &QString,
        show_hidden: bool,
        sort_key: i32,
        sort_desc: bool,
    ) -> QString {
        let mut entries = fs::list(Path::new(&path.to_string())).unwrap_or_default();
        entries.retain(|e| show_hidden || !e.hidden());
        fs::sort(&mut entries, fs::Key::from(sort_key), sort_desc);
        let items: Vec<String> = entries
            .iter()
            .take(4000)
            .map(|e| {
                let icon = if e.is_dir {
                    icons::folder()
                } else {
                    icons::file(e)
                };
                format!(
                    "{{\"name\":{},\"path\":{},\"isDir\":{},\"icon\":{},\"hidden\":{}}}",
                    json(&e.name),
                    json(&e.path),
                    e.is_dir,
                    json(&icon),
                    e.hidden()
                )
            })
            .collect();
        QString::from(&format!("[{}]", items.join(",")))
    }

    // `color` and `bright`: the accent colors ('#rrggbb') the glyphs are drawn in, normal and selected row
    // paired names read better than renamed ones; one place section after the other, read in order
    #[allow(clippy::similar_names, clippy::too_many_lines)]
    pub fn places(&self, color: &QString, bright: &QString) -> QString {
        let hex = |c: &QString| {
            Some(c.to_string())
                .filter(|c| {
                    c.len() == 7
                        && c.starts_with('#')
                        && c[1..].chars().all(|d| d.is_ascii_hexdigit())
                })
                .unwrap_or_else(|| "#ffffff".into())
        };
        let (color, bright) = (hex(color), hex(bright));
        let home = home();
        let (places, devices) = (i18n::tr("Favorites"), i18n::tr("Locations"));
        let name = |p: &str| volumes::display_name(p);
        // (section, name, path, icon name, volume)
        let mut items: Vec<(&str, String, String, &str, String)> = Vec::new();
        let mut seen: Vec<String> = Vec::new();
        // Favorites added by the user are removable
        let mut removable: Vec<String> = Vec::new();
        for (label, p, icon, user) in favorite_items() {
            items.push((places, label, p.clone(), icon, String::new()));
            if user {
                removable.push(p.clone());
            }
            seen.push(p);
        }
        // Folders often opened recently (outside favorites, home folder and root), 5 at most
        let frequent = i18n::tr("Recents");
        for v in visits::ranked()
            .into_iter()
            .filter(|v| v.path != home && v.path != "/" && !seen.contains(&v.path))
            .take(5)
        {
            items.push((
                frequent,
                name(&v.path),
                v.path.clone(),
                "folder",
                String::new(),
            ));
        }
        // Proximity sharing (the window's Nearby view, not a folder)
        if crate::tools::available("fili-share") {
            items.push((
                devices,
                i18n::tr("Nearby").to_string(),
                "nearby:".into(),
                "network-wireless",
                String::new(),
            ));
        }
        // Connected servers and shares (results view, not a folder)
        items.push((
            devices,
            i18n::tr("Network").to_string(),
            "network:".into(),
            "network-workgroup",
            String::new(),
        ));
        // What fills the disk (the window's Disk Usage view of the home folder, not a folder)
        items.push((
            devices,
            i18n::tr("Disk Usage").to_string(),
            "usage:".into(),
            "drive-harddisk",
            String::new(),
        ));
        items.push((
            devices,
            i18n::tr("Computer").to_string(),
            "/".into(),
            "computer",
            String::new(),
        ));
        // Removable volumes: not mounted, a click mounts them (path empty, dev set)
        for v in volumes::list() {
            items.push((
                devices,
                v.name,
                v.mount.unwrap_or_default(),
                "drive-removable-media",
                v.dev,
            ));
        }
        // MTP phones and cameras plugged in: a click mounts them (gvfs)
        for v in volumes::mtp_devices() {
            items.push((devices, v.name, String::new(), "phone", v.dev));
        }
        // Servers already used, not connected: a click reconnects them, ✕ forgets them
        // The shares mounted from a server follow its row, indented, each one ejectable
        let saved = volumes::saved_servers();
        let mounts: Vec<String> = volumes::network()
            .into_iter()
            .filter_map(|v| v.mount)
            .collect();
        let mut indented: Vec<String> = Vec::new();
        let mut placed: Vec<String> = Vec::new();
        for v in &saved {
            items.push((
                devices,
                v.name.clone(),
                String::new(),
                "network-server",
                v.dev.clone(),
            ));
            let (user, host, _) =
                volumes::address_parts(v.dev.strip_prefix(volumes::SRV).unwrap_or(""));
            for m in volumes::server_mounts(&mounts, &host, &user) {
                let Some(share) = volumes::share_name(&m) else {
                    continue;
                };
                if placed.contains(&m) {
                    continue;
                }
                placed.push(m.clone());
                indented.push(m.clone());
                items.push((
                    devices,
                    share,
                    m.clone(),
                    "folder-remote",
                    format!("{}{m}", volumes::GVFS),
                ));
            }
        }
        // Servers announced on the network (mDNS) that are not already listed: a click opens Connect to Server with the address
        let known: Vec<String> = saved
            .iter()
            .map(|v| v.dev.clone())
            .chain(volumes::network().into_iter().map(|v| v.dev))
            .collect();
        for s in discover::cached() {
            let host = s
                .uri
                .split_once("://")
                .map_or("", |(_, r)| r)
                .trim_end_matches('/');
            if !known.iter().any(|k| k.contains(host)) {
                items.push((
                    devices,
                    s.name,
                    String::new(),
                    "network-server",
                    format!("find:{}", s.uri),
                ));
            }
        }
        // Connected network drives (gvfs, NFS, CIFS, sshfs): ejectable like volumes
        for v in volumes::network() {
            // The shares of an SMB server are reached through the server's own row
            if v.mount
                .as_deref()
                .is_some_and(|m| m.contains("/smb-share:"))
            {
                continue;
            }
            items.push((
                devices,
                v.name,
                v.mount.unwrap_or_default(),
                "folder-remote",
                v.dev,
            ));
        }
        let _ = ops::ensure_trash(&ops::home_trash());
        let trash = if ops::trash_is_empty() {
            "user-trash"
        } else {
            "user-trash-full"
        };
        items.push((
            devices,
            i18n::tr("Trash").to_string(),
            ops::trash_files().to_string_lossy().into_owned(),
            trash,
            String::new(),
        ));
        // The FiliIcon the user chose for a folder (a favorite, a folder of a pinned tab) takes the place of the theme icon
        let chosen = favorite_icon_choices();
        let body: Vec<String> = items
            .iter()
            .map(|(s, n, p, i, dev)| {
                format!(
                    "{{\"section\":{},\"name\":{},\"path\":{},\"dev\":{},\"removable\":{},\"indent\":{},\"mono\":{},\"monoBright\":{},\"full\":{},\"kit\":{}}}",
                    json(s),
                    json(n),
                    json(p),
                    json(dev),
                    removable.contains(p),
                    // Only the share rows under a server (they have a volume): the same folder in Recents stays flat
                    !dev.is_empty() && indented.contains(p),
                    json(&icons::symbolic(i, &color)),
                    json(&icons::symbolic(i, &bright)),
                    *i == "user-trash-full",
                    json(&if p.is_empty() { String::new() } else { sidebar_kit_icon(p, &chosen) })
                )
            })
            .collect();
        QString::from(&format!("[{}]", body.join(",")))
    }

    pub fn start_path(&self) -> QString {
        let args: Vec<String> = crate::spare::args();
        let arg = pick::positional(&args).or_else(|| {
            pick::get()
                .map(|p| p.folder.clone())
                .filter(|f| !f.is_empty())
        });
        let start = crate::config::load().start.unwrap_or_else(home);
        let p = normalize(
            &arg.unwrap_or(start),
            &crate::spare::cwd().unwrap_or_else(home),
        );
        QString::from(&p.to_string_lossy().into_owned())
    }

    pub fn start_plain(&self) -> bool {
        pick::positional(&crate::spare::args()).is_none() && pick::get().is_none()
    }

    pub fn home(&self) -> QString {
        QString::from(&home())
    }

    pub fn publish_context(
        &self,
        location: &QString,
        selection: &QString,
        results: &QString,
        disabled: &QString,
    ) {
        let loc = location.to_string();
        if loc.is_empty() {
            crate::context::clear();
        } else {
            let off: Vec<String> = disabled
                .to_string()
                .split(',')
                .filter(|d| !d.is_empty())
                .map(String::from)
                .collect();
            crate::context::publish(
                "fili-file",
                &loc,
                &paths_of(selection),
                &results.to_string(),
                &off,
            );
        }
    }

    pub fn pid(&self) -> i32 {
        i32::try_from(std::process::id()).unwrap_or(i32::MAX)
    }

    pub fn reply(&self, id: i32, text: &QString) {
        crate::context::reply(id, &text.to_string());
    }

    pub fn start_info(&self) -> bool {
        crate::spare::args().iter().any(|a| a == "--info")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_icon_is_any_kit_icon_and_older_theme_choices_still_show() {
        let choices = vec![
            ("/a".to_string(), "rocket-ship".to_string()),
            ("/b".to_string(), "folder-music".to_string()),
            ("/c".to_string(), "Bad Name!".to_string()),
        ];
        assert_eq!(
            chosen_kit_icon("/a", &choices).as_deref(),
            Some("rocket-ship")
        );
        assert_eq!(
            chosen_kit_icon("/b", &choices).as_deref(),
            Some("headphones"),
            "a theme name of before: its kit icon"
        );
        assert_eq!(chosen_kit_icon("/c", &choices), None);
        assert_eq!(chosen_kit_icon("/d", &choices), None);
        // In the sidebar an older theme choice keeps its theme glyph: no kit icon for it
        assert_eq!(sidebar_kit_icon("/a", &choices), "rocket-ship");
        assert_eq!(sidebar_kit_icon("/b", &choices), "");
        assert_eq!(sidebar_kit_icon("/c", &choices), "");
        assert!(is_icon_name("folder-plus") && is_icon_name("mouse-pointer-2"));
        assert!(!is_icon_name("") && !is_icon_name("../x") && !is_icon_name(&"a".repeat(41)));
        // Every older theme choice has a kit icon of its own
        for t in FAVORITE_ICONS {
            assert!(
                t == "folder" || kit_icon_of(t) != "folder",
                "{t} falls back to a plain folder"
            );
        }
    }

    #[test]
    fn results_found_later_are_the_only_ones_added() {
        let e = |p: &str| fs::Entry {
            name: p.into(),
            path: p.into(),
            is_dir: false,
            size: 0,
            mtime: 0,
            exec: false,
            created: 0,
            mode: 0,
            uid: 0,
            kind: String::new(),
        };
        // /new ranks before the rows shown: it is still the only one to add, after them
        let added = missing(&[e("/a"), e("/b")], vec![e("/new"), e("/b"), e("/a")]);
        assert_eq!(
            added.iter().map(|x| x.path.as_str()).collect::<Vec<_>>(),
            ["/new"]
        );
    }

    #[test]
    fn favorites_follow_the_saved_order() {
        let mut v = vec!["/a".to_string(), "/b".into(), "/c".into(), "/d".into()];
        // /c and /a are known (c first); /b and /d are new and keep their order after them
        order_by_saved(&mut v, |p| p, &["/c".to_string(), "/a".into()]);
        assert_eq!(v, ["/c", "/a", "/b", "/d"]);
    }

    #[test]
    fn a_favorite_moves_one_step_and_stops_at_the_ends() {
        let mut v = vec!["/a".to_string(), "/b".into(), "/c".into()];
        assert!(shift_path(&mut v, "/b", -1));
        assert_eq!(v, ["/b", "/a", "/c"]);
        assert!(!shift_path(&mut v, "/b", -1), "already first");
        assert!(shift_path(&mut v, "/b", 1));
        assert_eq!(v, ["/a", "/b", "/c"]);
        assert!(shift_path(&mut v, "/c", -1));
        assert_eq!(v, ["/a", "/c", "/b"]);
        assert!(!shift_path(&mut v, "/b", 1), "already last");
        assert!(!shift_path(&mut v, "/zz", 1), "unknown path");
    }

    #[test]
    fn a_favorite_dropped_at_a_position() {
        let mut v = vec!["/a".to_string(), "/b".into(), "/c".into(), "/d".into()];
        assert!(place_path(&mut v, "/a", 2));
        assert_eq!(v, ["/b", "/c", "/a", "/d"]);
        assert!(place_path(&mut v, "/d", 0));
        assert_eq!(v, ["/d", "/b", "/c", "/a"]);
        assert!(place_path(&mut v, "/d", 99), "past the end: last");
        assert_eq!(v, ["/b", "/c", "/a", "/d"]);
        assert!(!place_path(&mut v, "/d", 3), "already there");
        assert!(!place_path(&mut v, "/zz", 1));
    }

    #[test]
    fn ui_state_file() {
        let t = ui_set("", "col.size", "120");
        assert_eq!(t, "col.size=120\n");
        let t = ui_set(&t, "preview", "340");
        assert_eq!(ui_get(&t, "col.size"), "120");
        assert_eq!(ui_get(&t, "preview"), "340");
        assert_eq!(ui_get(&t, "col.kind"), "");
        // Replacing does not duplicate; empty removes; an "=" or a line break does not break the format
        let t = ui_set(&t, "col.size", "150");
        assert_eq!(t, "col.size=150\npreview=340\n");
        assert_eq!(ui_set(&t, "col.size", ""), "preview=340\n");
        let t = ui_set(&t, "a=b", "x\ny");
        assert_eq!(
            (ui_get(&t, "a-b"), t.lines().count()),
            ("x y".to_string(), 3)
        );
        assert_eq!(ui_set("preview=1\n", "preview", ""), "");
    }

    #[test]
    fn parses_clipboard() {
        assert_eq!(
            parse_clip("cut\nfile:///tmp/a%20b\nfile:///tmp/c", true),
            (vec!["/tmp/a b".into(), "/tmp/c".into()], Some(true))
        );
        assert_eq!(
            parse_clip("copy\nfile:///tmp/a", true),
            (vec!["/tmp/a".into()], Some(false))
        );
        assert_eq!(
            parse_clip("# x\r\nfile:///tmp/a\r\nhttp://x/y\r\n", false),
            (vec!["/tmp/a".into()], None)
        );
    }

    #[test]
    fn suggests_paths_like_fzf() {
        let d = std::env::temp_dir().join(format!("fili-file-suggest-{}", std::process::id()));
        std::fs::create_dir_all(d.join("Documents")).unwrap();
        std::fs::create_dir_all(d.join("Downloads")).unwrap();
        std::fs::write(d.join("notes.txt"), "x").unwrap();
        std::fs::write(d.join(".secret"), "x").unwrap();
        let base = d.to_string_lossy().into_owned();
        let names = |t: &str| {
            suggest(t, 10)
                .into_iter()
                .map(|(n, _, dir)| format!("{n}{}", if dir { "/" } else { "" }))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            names(&format!("{base}/")),
            vec!["Documents/", "Downloads/", "notes.txt"]
        );
        assert_eq!(names(&format!("{base}/dow")), vec!["Downloads/"]);
        assert_eq!(names(&format!("{base}/dcs")), vec!["Documents/"]);
        // A dot: hidden files come in, and the name that starts with the dot comes first
        assert_eq!(names(&format!("{base}/."))[0], ".secret");
        assert!(!names(&format!("{base}/n")).contains(&".secret".to_string()));
        assert!(names(&format!("{base}/zzz")).is_empty());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn normalizes_paths() {
        let h = home();
        assert_eq!(
            normalize("~/a/../b/./c", "/"),
            PathBuf::from(format!("{h}/b/c"))
        );
        assert_eq!(
            normalize("file:///tmp/a%20b", "/"),
            PathBuf::from("/tmp/a b")
        );
        assert_eq!(normalize("../x", "/usr/share"), PathBuf::from("/usr/x"));
        assert_eq!(normalize("/..", "/"), PathBuf::from("/"));
    }

    #[test]
    fn archive_names() {
        assert_eq!(archive_stem("photos.TAR.GZ").as_deref(), Some("photos"));
        assert_eq!(archive_stem("a.b.zip").as_deref(), Some("a.b"));
        assert_eq!(archive_stem(".zip"), None);
        assert_eq!(archive_stem("notes.txt"), None);
    }

    #[test]
    fn decodes_percent() {
        assert_eq!(percent_decode("caf%C3%A9%2"), "café%2");
    }
}
