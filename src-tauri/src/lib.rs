// 本体コードでの unwrap / expect / panic を段階的に禁止するクレートレベル lint。
// テストコードは src-tauri/clippy.toml の allow-*-in-tests で除外済み。
// やむを得ず残す箇所には #[allow(...)] + 根拠コメントを付けること。
#![warn(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::todo,
    clippy::unimplemented
)]

mod advisor_ignore;
mod ai;
mod assertions;
mod atomic_write;
mod cache;
// 参照引数を持つ async コマンドの戻り値型チェック (tauri-macros の wrapper.rs) が
// `unreachable!()` を生成し、clippy::unreachable を誤検知する (手書きではない)。
// マクロ由来の誤検知を抑えるためこのモジュールに限り許可する。tauri 更新時に
// この allow が不要になっていないか見直すこと。手書きの
// `unreachable!` / `todo!` / `unimplemented!` は commands/mod.rs のメタテスト
// (panic_macro_guard) が、直前の allow + 根拠コメント無しなら失敗させて補っている。
#[allow(clippy::unreachable)]
mod commands;
mod db;
mod diagnostics;
mod error;
mod flight_recorder;
mod history;
mod import_templates;
mod json_store;
mod json_tolerant;
mod logical_relations;
mod logs;
mod perf;
mod plan_watch;
mod profiles;
mod sandboxes;
mod schema_drift;
mod snippets;
mod sql_credentials;
mod ssh;
mod ssm;
mod state;
mod store_lock;
mod table_stat_store;
mod tasks;
mod text_encoding;
mod timelapse;

/// Test-only re-exports. Not part of the public API; subject to change.
#[doc(hidden)]
pub mod __test_api {
    pub use crate::ai::sse::AiUsage;
    pub use crate::ai::usage::AiUsageRecord;
    pub use crate::assertions::transfer::ImportRejection;
    pub use crate::assertions::{Assertion, AssertionRule, RowCountOp};
    pub use crate::commands::ai::{AiConnectionStatus, AiConnectionTestResult, AiStreamMessage};
    pub use crate::commands::assertions::{
        AcceptedValuesCandidates, AssertionOutcome, AssertionPrevious, ImportAssertionsResult,
    };
    pub use crate::commands::broadcast::{BroadcastEnvReport, BroadcastMessage};
    pub use crate::commands::listen::{run_listener as run_pg_listener, PgListenMessage};
    pub use crate::db::advisor::{
        analyze, AdvisorDiff, AdvisorInput, HealthFinding, IndexOverlap, IndexOverlapKind, RuleId,
        SchemaHealthReport, Severity, SkippedRule, TableFixPlan, TableMeta, UnusedIndexEntry,
        UnusedIndexStats,
    };
    pub use crate::db::aws_iam::AwsIamConfig;
    pub use crate::db::broadcast_diff::{BroadcastDiff, ChangedRow, DiffMode};
    pub use crate::db::cross_compare::{NormalizeKind, NormalizedColumn};
    pub use crate::db::data_diff::{
        compute_data_diff, generate_data_sync_sql, DataDiff, RowDiff, RowStatus,
    };
    pub use crate::db::deadlock::{
        classify_report_age, parse_innodb_deadlock, parse_pg_deadlock_detail, DeadlockAnalysis,
        InnodbDeadlockView, InnodbLock, InnodbTransaction, PgDeadlockEdge, PgDeadlockProcess,
        PgDeadlockView, SqliteBusyView, SqliteTxHolder,
    };
    pub use crate::db::diff::{
        compute_schema_diff, CheckDiff, ColumnDiff, DiffForeignKey, DiffIndex, DiffStatus,
        ForeignKeyDiff, GeneratedDiff, IndexDiff, SchemaDiff, TableDiff, TargetTableSnapshot,
    };
    pub use crate::db::inspector::{normalize_sql_fingerprint, NPlusOneOptions, StatementDeltaRow};
    pub use crate::db::js_compat::{collation_key, js_number_to_string, js_to_number};
    pub use crate::db::masking::{ColumnMask, DatePrecision, MaskRule};
    pub use crate::db::object_diff::{replace_object_sql, ObjectComparison, ObjectDiff};
    pub use crate::db::privileges::{
        generate_alter_password_sql, generate_create_user_sql, generate_drop_user_sql,
        generate_grant_sql, generate_revoke_sql, generate_role_grant_sql, generate_role_revoke_sql,
        GrantSpec, PrivilegeFlags, UserSpec,
    };
    pub use crate::db::profile::{
        ColumnOverview, ColumnProfile, ProfileHistogramBucket, ProfileValueCount,
        TableProfileOverview,
    };
    pub use crate::db::read_only_scope::scope as read_only_scope;
    pub use crate::db::refresh_diff::{
        PatchPayload, PatchRun, RefreshBuilder, RefreshOutcome, RefreshSnapshot,
        RefreshSnapshotStore,
    };
    pub use crate::db::replication::{
        ReplicationDirection, ReplicationLink, ReplicationRole, ReplicationSlot, ReplicationStatus,
    };
    pub use crate::db::result_ops::{
        column_stats, duplicate_keys, find, sort_filter, ColumnStatsOut, DuplicateKeysOut,
        FilterOp, FilterSpec, FindHit, FindOptions, FindOutput, NullMode, SortKind, SortSpec,
    };
    pub use crate::db::result_store::{
        approx_row_bytes, ResultBuilder, ResultStore, MIN_RETAIN_ROWS, RESULT_GONE,
    };
    pub use crate::db::sandbox::filter_out_keys;
    pub use crate::db::savepoint::{
        create_sql as savepoint_create_sql, release_sql as savepoint_release_sql,
        rollback_to_sql as savepoint_rollback_to_sql,
    };
    pub use crate::db::server_stop::{scope as server_stop_scope, ServerStopCtx, StopGuard};
    pub use crate::db::sqlite_rebuild::{
        plan_table_rebuild, RebuildChangedGenerated, RebuildCheck, RebuildColumnEdit,
        RebuildForeignKey, RebuildForeignKeyRef, RebuildNewColumn, RebuildNewGenerated,
        SqliteRebuildEdit, SqliteRebuildPlan, SqliteRebuildRisk, SqliteRebuildRiskKind,
    };
    pub use crate::db::stream_batch::{StreamBatcher, StreamStats, StreamStatsSnapshot};
    pub use crate::db::sync::{generate_sync_sql, SyncKind, SyncPlan, SyncStatement};
    pub use crate::db::types::{
        CheckConstraintInfo, Column, DbUserInfo, ExtensionDependent, ExtensionInfo,
        ExtensionsOverview, ForeignKey, GeneratedColumnInfo, IndexInfo, KillOutcomeStatus,
        KillProcessOutcome, KillProcessesResult, LiveQuery, LocalTableMeta, PreviewResult,
        ProcessInfo, ProcessListItem, ProcessProgress, ProcessProgressKind, PublicationInfo,
        PublicationTable, QueryResult, QueryStatsSupport, RlsTable, RoutineParameter,
        RoutineSignature, SchemaObject, ServerInfo, ServerMessage, ServerMessageSeverity,
        ServerMetrics, ServerVariable, SqliteFkViolation, SqliteMaintenanceAction,
        SqliteMaintenanceResult, StreamBatch, TableColumnInfo, TableComment, TableExtrasInfo,
        TablePartition, TablePartitions, TablePrivilegeRow, TableReplicaIdentity, TableRowEstimate,
        TableRowIdentity, TableSchema, TableSizeInfo, TableTrigger, UserPrivileges, Value,
    };
    pub use crate::db::upsert::{ConflictMode, ImportConflict};
    pub use crate::db::{
        apply_auto_limit, apply_auto_limit_for, classify_write_kind, classify_write_kind_for,
        decide_auto_limit_for, is_read_only_sql, is_read_only_sql_for, is_session_init_sql,
        is_session_init_sql_for, sql_may_change_schema, AutoLimitSkip, Connection,
        DbConnectOptions, DriverKind, SqliteAttachment, SslMode, WriteCapture, WriteKind,
    };
    pub use crate::db::{key_is_unique_in, ResolvedRowKey, RowKeyKind};
    pub use crate::error::AppError;
    pub use crate::flight_recorder::undo::{
        build_redo_plan, build_redo_plan_with_columns, build_undo_plan,
        build_undo_plan_with_columns, UndoConflict, UndoPlan,
    };
    pub use crate::flight_recorder::{NewWriteCapture, WriteCaptureRecord, WriteCaptureSummary};
    pub use crate::logical_relations::{
        LogicalRelation, LogicalRelationInput, LogicalRelationRejection,
        LogicalRelationsImportParse,
    };
    pub use crate::plan_watch::{
        compare_plans, explain_prefix, explain_snapshot, ops_from_payload, plan_fingerprint,
        snapshot_from_result, PayloadKind as PlanPayloadKind, PlanChange, PlanOp,
        DEFAULT_ROW_FACTOR,
    };
    pub use crate::profiles::{ConnectionProfile, SshAuthMethod, SshJumpProfile, SshProfile};
    pub use crate::schema_drift::{
        build_payload as build_drift_payload, capture_payload as capture_drift_payload,
        fingerprint_payload as fingerprint_drift_payload,
        resolve_capture_database as resolve_drift_database, summarize_payloads as summarize_drift,
        DriftSummary, SnapshotPayload as DriftSnapshotPayload,
    };
    pub use crate::ssh::config_parser::{parse_proxy_jump, resolve_host, ResolvedSshHost};
    pub use crate::ssh::known_hosts::KnownHost;
    pub use crate::ssh::known_hosts_history::{KnownHostAction, KnownHostEvent};
    pub use crate::ssh::known_hosts_import::{ImportCandidate, ImportScan, ImportStatus};
    pub use crate::ssh::{SshConfig, SshJumpConfig, SshTunnel};
    pub use crate::ssm::SsmConfig;
    pub use crate::state::{AppState, PgListenControl, Session, StreamHandle, StreamKind};

    // コメント/リテラル・マスキングの実装横断ゴールデン (#988)。read-only 判定・
    // auto-limit・stacked 検出・危険 SQL 検出など全安全網が乗る「マスクしてから
    // キーワード走査」という共通土台そのものを固定する。マスク関数
    // (`db::mod::mask_for_analysis_conservative` / `mask_for_driver`) は
    // `Vec<char>` を受け取り `Vec<char>` を返すため、JSON フィクスチャとの
    // 突き合わせに使いやすい `&str -> String` の薄いラッパーをここで公開する
    // (`quote_ident` / `sql_literal` と同じ理由・同じパターン)。
    /// ドライバ非依存の呼び出し口 (`is_read_only_sql` 等) が使う保守的マスク。
    /// バックスラッシュを文字列エスケープと見なさない標準解釈。
    pub fn mask_for_analysis_conservative(sql: &str) -> String {
        let chars: Vec<char> = sql.chars().collect();
        crate::db::mask_for_analysis_conservative(&chars)
            .into_iter()
            .collect()
    }

    /// `driver` の文字列エスケープ規則でマスクする (#852)。MySQL だけ `\` を
    /// エスケープ文字として扱う。
    pub fn mask_for_driver(driver: DriverKind, sql: &str) -> String {
        let chars: Vec<char> = sql.chars().collect();
        crate::db::mask_for_driver(driver, &chars)
            .into_iter()
            .collect()
    }

    /// 資格情報リテラルの伏せ字化 (#2174)。共有ゴールデン
    /// (`tests/credential_redact_golden.rs`) が `&str -> String` で突き合わせる。
    pub fn redact_credentials(driver: DriverKind, sql: &str) -> String {
        crate::sql_credentials::redact_credentials(sql, driver).into_owned()
    }

    /// サーバのエラー文からの資格情報の伏せ字化 (#2174)。
    pub fn redact_error_text(driver: DriverKind, error: &str, sql: &str) -> String {
        crate::sql_credentials::redact_error_text(error, sql, driver)
    }

    /// バックエンドの stacked 文検出 (#852)。文境界ゴールデン (#1074、
    /// `tests/statement_split_golden.rs`) が「フロントの文分割器が 2 文以上と見る
    /// 入力は、バックエンドも必ず stacked と判定する」ことを検証するために公開する。
    pub fn has_stacked_statements_for(driver: DriverKind, sql: &str) -> bool {
        crate::db::has_stacked_statements_for(driver, sql)
    }

    // zod ⇔ serde ゴールデン (#824) が代表インスタンスを組み立てるための追加の
    // レスポンス/永続化型の再エクスポート。いずれも非公開モジュール配下にあるため、
    // 内部モジュールを丸ごと public にせずここでピンポイントに公開する。
    pub use crate::commands::connection::ConnectResponse;
    pub use crate::commands::logs::{LogView, PerfStatus};
    pub use crate::commands::profiles::{ImportResult, ProfileWithSecretFlags, SkippedProfile};
    pub use crate::commands::query::CancelStreamResult;
    pub use crate::commands::sandbox::{
        SandboxCreateResponse, SandboxResetResult, SandboxSchemaDiffResult, SandboxTableDiffResult,
    };
    pub use crate::commands::snippets::{
        ScopeResetByStrategy, SnippetConflict, SnippetImportPreview, SnippetImportResult,
    };
    pub use crate::db::sandbox::SandboxTableSpec;
    pub use crate::history::HistoryEntry;
    pub use crate::import_templates::{ImportTemplate, TemplateColumn};
    pub use crate::perf::PerfSample;
    pub use crate::profiles::secrets::KeyringStatus;
    pub use crate::sandboxes::{SandboxRecord, SandboxRowFilter};
    pub use crate::snippets::{Snippet, SnippetScope};

    // `commands::import::CsvPreview` はコマンドモジュール内に定義されているが、
    // フィクスチャ生成専用のため struct そのものを再公開する。
    pub use crate::commands::import::CsvPreview;

    // 検索系 (#1261): グローバルオブジェクト検索 / Where-used / 値検索。純ロジックは共有
    // ゴールデン (`tests/{object_search,where_used,data_search}_golden.rs`) が、コマンド層の
    // コアは SQLite 統合テスト (`tests/search_integration.rs`) が Tauri 無しで駆動する。
    pub use crate::commands::search::{
        data_search_core, find_where_used_report, search_schema_objects_core, DataSearchEntry,
        DataSearchMessage, DataSearchRequest, ObjectSearchScope, WhereUsedEmptyDefinition,
        WhereUsedFailure, WhereUsedMatch, WhereUsedMessage, WhereUsedReport,
    };
    pub use crate::db::data_search::{
        build_column_predicate, build_table_scan_sql, classify_for_search, classify_type_name,
        is_numeric_term, parse_scan_row, search_target_for_kind, should_skip_table_for_scan,
        CellKind, ColumnHit, MatchMode, ScanColumn, SearchTarget, TableScanSql,
    };
    pub use crate::db::object_search::{ObjectHit, ObjectIndex};
    pub use crate::db::where_used::{
        analyze_definition, find_references, prepare_for_reference_scan, DefinitionAnalysis,
        ReferenceConfidence, ReferenceLine, WhereUsedTarget,
    };

    // 接続間データ転送 (#986)。Tauri を介さずに統合テストから駆動するコア。
    pub use crate::commands::transfer::{
        preview_transfer_inner, transfer_data_inner, TransferColumnInfo, TransferOutcome,
        TransferPreview, TransferRequest,
    };
    // 変更履歴 (監査) トリガー生成 (#2305)。統合テストから駆動するコア。
    pub use crate::commands::audit_trigger::{generate_audit_ddl_core, get_audit_status_core};
    pub use crate::db::audit_trigger::{AuditDdl, AuditOptions, AuditStatus};
    // サブセット抽出 (#2241)。Tauri を介さずに統合テストから駆動するコア。
    pub use crate::commands::row_merge::{
        apply_row_merge_inner, preview_row_merge_inner, RowMergeCaptureOutcome, RowMergeChild,
        RowMergeColumn, RowMergeConflict, RowMergeOptions, RowMergeOutcome, RowMergePreview,
    };
    pub use crate::commands::subset::{
        preview_subset_inner, run_subset_inner, ExistingRows, SubsetColumnInfo, SubsetColumnMask,
        SubsetOutcome, SubsetOutput, SubsetPreview, SubsetRequest, SubsetTablePreview,
    };
    pub use crate::db::row_merge::{
        ConflictPolicy, MergeBlocker, MergeWarning, RowMergeExpected, RowMergePick,
        RowMergeRequest, UndoDecline,
    };
    pub use crate::db::subset::SubsetWarning;
    // 実行計画のインデックス試算 (#2326)。
    pub use crate::commands::index_whatif::{
        get_index_whatif_support_inner, run_index_whatif_inner,
    };
    pub use crate::db::index_whatif::{
        IndexWhatIfAction, IndexWhatIfMethod, IndexWhatIfModeSupport, IndexWhatIfOutcome,
        IndexWhatIfRequest, IndexWhatIfSupport, IndexWhatIfUnavailable,
    };
    // 行の子レコードごとの複製 (#2304)。
    pub use crate::commands::clone_rows::{
        clone_rows_inner, preview_clone_rows_inner, CloneKeyMapping, CloneRowsOutcome,
        CloneRowsPreview, CloneTableOutcome, CloneTablePreview,
    };
    pub use crate::db::clone_rows::{
        CloneColumnRule, KeyColumnReport, KeyRule, KeyStatus, UniqueConflict,
    };
    pub use crate::db::transfer::{
        ColumnSpec, LossyConversion, LossyKind, OverrideKind, TransferMode, TypeOverride,
    };

    // IPC レスポンス型の serde ゴールデン網羅 (#1243)。`#[tauri::command]` の戻り値型を
    // `serde_schema_parity.rs` のフィクスチャへ載せるための追加の再エクスポート
    // (`serdeCoverageParity.test.ts` が戻り値型の載せ漏れを CI で検出する)。
    pub use crate::commands::connection::HealthProbeItem;
    pub use crate::commands::diff::DataDiffHandle;
    pub use crate::commands::dump::DumpOptions;
    pub use crate::commands::dump_native::dump_native_core;
    pub use crate::commands::dump_tools::{DumpToolInstallPlan, DumpToolStatus};
    pub use crate::commands::flight_recorder::{
        ExportPlanOutcome, UndoBatchPreviewResponse, UndoOutcome, UndoPreviewResponse,
    };
    pub use crate::commands::plan_watch::{PlanWatchRefresh, PlanWatchRefreshError};
    pub use crate::commands::profile_backup::{EncryptedExportResult, EncryptedImportResult};
    pub use crate::commands::schema::{
        column_dependencies_core, view_rebuild_plan_core, AlterTableContext,
        ColumnDependencyReport, SchemaCacheTime,
    };
    pub use crate::commands::schema_drift::{RevertSql, SchemaDriftCapture};
    pub use crate::commands::ssh::ResolvedSshAlias;
    pub use crate::commands::timelapse::{CaptureOutcome, WatchOutcome};
    pub use crate::db::assertions::AssertionSql;
    pub use crate::db::column_deps::ColumnDependency;
    pub use crate::db::diff::TableColumns;
    pub use crate::db::sandbox::SandboxConflict;
    pub use crate::db::schema_insight::{IncomingForeignKey, TableStatPrevious, TableStatistic};
    pub use crate::db::types::DatabaseTables;
    pub use crate::db::view_rebuild::{
        RebuildBlocker, RebuildViewSummary, ViewKind, ViewRebuildPlan,
    };
    pub use crate::plan_watch::store::{PlanGeneration, WatchEntry};
    pub use crate::schema_drift::{
        GenerationMeta as DriftGenerationMeta, TableChangeStatus, TableChangeSummary,
    };
    pub use crate::tasks::maintenance::{mysql_maintenance_errors, TaskMaintenanceKind};
    pub use crate::tasks::scheduler::TaskRunProgressEvent;
    pub use crate::tasks::{
        AssertionRunRecord, ConnectRetry, SchedulerSettings, TaskAction, TaskDefinition, TaskRun,
        TaskSchedule,
    };
    pub use crate::timelapse::{
        GenerationDiff, GenerationMeta as TimelapseGenerationMeta, RowHistory, RowHistoryEntry,
        TableWatch,
    };

    // ローカル横断クエリ (#740) — Tauri を経由せずに統合テストから駆動できるよう、
    // 各 IPC ハンドラの `_inner` コア (State なし) を再公開する。
    pub use crate::commands::local::{
        create_local_session_inner, drop_local_table_inner, list_local_tables_inner,
        register_local_table_inner, save_local_database_inner, RegisterLocalTableRequest,
        MAX_LOCAL_TABLE_ROWS,
    };

    // 結果ハンドル (#1264) の IPC コア (State なし)。
    pub use crate::commands::result::{
        render_export_text_inner, resolve_rows, result_column_stats_inner,
        result_duplicate_keys_inner, result_find_inner, result_sort_filter_inner,
        RenderExportRequest,
    };

    // ストリーミングイベントの emit ペイロード構造体 (#825)。上記と同じくフィクスチャ
    // 生成専用のピンポイント再エクスポート。
    //
    // `commands::query` の Query/Preview ストリーム (#1096) は `app.emit()` の
    // 個別イベント構造体ではなく、Tauri Channel で送る 1 本のタグ付き enum
    // (`QueryStreamMessage` / `PreviewStreamMessage`) に統合済み。Export/Dump/
    // Import は引き続き個別の emit ペイロード構造体のまま。
    pub use crate::commands::cell_blob::{BlobFolderIssue, BlobFolderSaveResult, CellBlobProbe};
    pub use crate::commands::connection::ConnectPhaseEvent;
    pub use crate::commands::dump::{DumpDoneEvent, DumpErrorEvent, DumpProgressEvent};
    pub use crate::commands::export::{ExportDoneEvent, ExportErrorEvent, ExportProgressEvent};
    pub use crate::commands::file::{SqlEncodingPreview, SqlFileContent};
    pub use crate::commands::import::{
        ImportDoneEvent, ImportDryRunResult, ImportErrorEvent, ImportProgressEvent,
        ImportStartedEvent, SheetImportResult, SkippedRowInfo,
    };
    pub use crate::commands::query::{
        PreviewStreamMessage, QueryStreamMessage, StreamCancelledEvent,
    };
    pub use crate::commands::script::{
        BatchStatementResult, BatchStatus, BatchStreamMessage, FileStamp, ScriptAnalyzedEvent,
        ScriptDoneEvent, ScriptErrorEvent, ScriptFailure, ScriptOptions, ScriptProgress,
        ScriptProgressEvent, ScriptRun, UnclosedTxPolicy,
    };
    pub use crate::db::script_analysis::ScriptAnalysis;
    pub use crate::db::tx_options::{TxIsolation, TxOptions};
    pub use crate::text_encoding::{EncodingPreview, TextEncoding};

    /// 危険文判定 ([`crate::db::script_analysis::classify_dangerous`]) の種別名。
    /// フロント `analyzeDangerousSql` の `DangerKind` と同じ文字列で、共有ゴールデン
    /// (`tests/dangerous_sql_golden.rs`) が使う。危険でなければ `None`。
    pub fn classify_dangerous_kind(driver: DriverKind, sql: &str) -> Option<&'static str> {
        use crate::db::script_analysis::{classify_dangerous, DangerKind};
        classify_dangerous(driver, sql).map(|k| match k {
            DangerKind::DeleteNoWhere => "deleteNoWhere",
            DangerKind::UpdateNoWhere => "updateNoWhere",
            DangerKind::Drop => "drop",
            DangerKind::Truncate => "truncate",
            DangerKind::DropColumn => "dropColumn",
            DangerKind::DropConstraint => "dropConstraint",
        })
    }

    /// スクリプト文字列を事前確認 (ドライラン) の集計にかける (#1535)。ファイル入出力も
    /// ストリーミング読みも通さず、分割 → 文ごとの解析だけを駆動する。
    pub fn analyze_script_text(
        driver: DriverKind,
        enforce_read_only: bool,
        sql: &str,
    ) -> ScriptAnalysis {
        let mut analyzer =
            crate::db::script_analysis::ScriptAnalyzer::new(driver, enforce_read_only);
        for stmt in crate::db::script::split_script(driver, sql) {
            analyzer.push(&stmt);
        }
        analyzer.finish()
    }

    /// テキストを指定の文字コードのバイト列にする (`text_encoding::encode`)。
    pub fn encode_text(text: &str, encoding: TextEncoding) -> crate::error::Result<Vec<u8>> {
        crate::text_encoding::encode(text, encoding)
    }

    /// `.sql` スクリプトのストリーミング文分割 (#973) を一括で行い、各文の本文だけを
    /// 返す。フロント `splitSqlStatements` との共有ゴールデン
    /// (`tests/script_split_golden.rs`) 用。
    pub fn split_script(driver: DriverKind, sql: &str) -> Vec<String> {
        crate::db::script::split_script(driver, sql)
            .into_iter()
            .map(|s| s.sql)
            .collect()
    }

    /// `run_sql_script` の本体 (ファイル読み + 文分割 + 文ごとの read-only ガード +
    /// 実行 + トランザクション制御) を Tauri ランタイム無しで駆動する (#973)。
    /// `committed` はキャンセル時に `cancel_stream` が報告する確定済み文数。
    pub async fn run_sql_script_via_core<F>(
        session: std::sync::Arc<Session>,
        path: &str,
        database: Option<&str>,
        options: ScriptOptions,
        committed: std::sync::Arc<std::sync::atomic::AtomicU64>,
        on_progress: F,
    ) -> crate::error::Result<ScriptRun>
    where
        F: FnMut(ScriptProgress),
    {
        let stamp = crate::commands::script::script_file_stamp(path).await?;
        crate::commands::script::check_expected_file(options.expected_file, stamp)?;
        let total = stamp.size;
        let (file, encoding) =
            crate::commands::script::open_script_file(path, options.encoding).await?;
        let options = ScriptOptions {
            encoding: Some(encoding),
            ..options
        };
        crate::commands::script::run_script_core(
            session,
            file,
            total,
            database.map(str::to_string),
            options,
            committed,
            on_progress,
        )
        .await
    }

    /// `run_sql_batch` (エディタのバッチ実行, #1256) の本体を Tauri ランタイム無しで
    /// 駆動する。各文の結果を順に集めて、ランナーの終了状態と一緒に返す。
    pub async fn run_sql_batch_via_core(
        session: std::sync::Arc<Session>,
        sql: &str,
        database: Option<&str>,
        stop_on_error: bool,
        preview_rows: usize,
        committed: std::sync::Arc<std::sync::atomic::AtomicU64>,
    ) -> crate::error::Result<(ScriptRun, Vec<BatchStatementResult>)> {
        run_sql_batch_via_core_with(
            session,
            sql,
            database,
            stop_on_error,
            preview_rows,
            false,
            None,
            committed,
        )
        .await
        .map(|(run, results, _)| (run, results))
    }

    /// [`run_sql_batch_via_core`] に全体を包む指定と DML 記録 (#1626) を足した版。
    /// 記録した文の数 (`captured`) も返す。
    #[allow(clippy::too_many_arguments)]
    pub async fn run_sql_batch_via_core_with(
        session: std::sync::Arc<Session>,
        sql: &str,
        database: Option<&str>,
        stop_on_error: bool,
        preview_rows: usize,
        wrap_in_transaction: bool,
        capture_batch_id: Option<&str>,
        committed: std::sync::Arc<std::sync::atomic::AtomicU64>,
    ) -> crate::error::Result<(ScriptRun, Vec<BatchStatementResult>, u64)> {
        let stats = std::sync::Arc::new(crate::commands::script::BatchCaptureStats::default());
        let capture = capture_batch_id.map(|b| crate::commands::script::BatchCaptureConfig {
            row_cap: crate::db::DEFAULT_CAPTURE_ROW_CAP,
            retention_days: None,
            batch_id: b.to_string(),
            stats: stats.clone(),
        });
        let results = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let sink = results.clone();
        let run = crate::commands::script::run_batch_core(
            session,
            sql.to_string(),
            database.map(str::to_string),
            stop_on_error,
            preview_rows,
            wrap_in_transaction,
            capture,
            committed,
            move |r| {
                if let Ok(mut g) = sink.lock() {
                    g.push(r);
                }
            },
        )
        .await?;
        let collected = results.lock().map(|g| g.clone()).unwrap_or_default();
        Ok((
            run,
            collected,
            stats.captured.load(std::sync::atomic::Ordering::SeqCst),
        ))
    }

    /// エクスポート 1 件分を実ファイルではなくメモリへ書き出す (#879)。
    /// `commands::export::write_export_to` — 実ファイル出力と**同じ**振り分け /
    /// ライタ — をそのまま通すので、フロントの `exportPreview.ts` との共有
    /// ゴールデン (`tests/export_format_golden.rs`) は「プレビュー = 実出力」を
    /// 直接検証できる。
    pub fn export_bytes(
        format: crate::commands::export::ExportFormat,
        columns: &[Column],
        rows: &[Vec<Value>],
        query: Option<&str>,
        driver: Option<DriverKind>,
        table: Option<String>,
        batch_size: Option<usize>,
    ) -> crate::error::Result<Vec<u8>> {
        let opts = crate::commands::export::SqlExportOpts::build(driver, table, batch_size);
        let mut buf = Vec::new();
        crate::commands::export::write_export_to(
            &mut buf, format, columns, rows, query, &opts, None,
        )?;
        Ok(buf)
    }

    /// SQL 形式を衝突時の書き方付きでメモリへ書き出す (UPSERT, #1624)。共有ゴールデンの
    /// `conflictCases` を実ファイル出力と同じ `write_export_to` で検証するためのもの。
    pub fn export_sql_with_conflict(
        columns: &[Column],
        rows: &[Vec<Value>],
        driver: DriverKind,
        table: &str,
        batch_size: usize,
        conflict: SqlConflict,
    ) -> crate::error::Result<Vec<u8>> {
        let opts = crate::commands::export::SqlExportOpts::build(
            Some(driver),
            Some(table.to_string()),
            Some(batch_size),
        )
        .with_conflict(Some(conflict));
        let mut buf = Vec::new();
        crate::commands::export::write_export_to(
            &mut buf,
            crate::commands::export::ExportFormat::Sql,
            columns,
            rows,
            None,
            &opts,
            None,
        )?;
        Ok(buf)
    }

    pub use crate::commands::export::{
        ExportFormat, ExportResult, ExportTruncation, SqlConflict, SqlConflictMode,
    };

    /// xlsx エクスポートで 1 つの値がどのセルになるかを文字列で表す (#711)。
    /// 書き出し ([`crate::commands::export_xlsx::XlsxSheetWriter`]) が従う判定
    /// `xlsx_cell` をそのまま通すので、共有ゴールデン
    /// (`tests/export_format_golden.rs`) が xlsx のセル型・値を固定できる。
    /// 表記: 空セル `-` / 真偽 `b:true` / 数値 `n:<f64 の Display>` / 文字列 `s:<本文>`。
    pub fn xlsx_cell_repr(value: &Value, column: Option<&Column>) -> String {
        use crate::commands::export_xlsx::{xlsx_cell, XlsxCell};
        match xlsx_cell(value, column) {
            XlsxCell::Blank => "-".to_string(),
            XlsxCell::Bool(b) => format!("b:{b}"),
            XlsxCell::Number(n) => format!("n:{n}"),
            XlsxCell::Text(s) => format!("s:{s}"),
        }
    }

    /// SQL 識別子引用の単一実装 (`db::sync::quote_ident`)。`pub(crate)` のため
    /// `pub use` で再公開できず、薄いラッパーで露出する。実装横断ゴールデン
    /// (`tests/sql_quoting_golden.rs`、#880) が使う。
    pub fn quote_ident(driver: DriverKind, name: &str) -> String {
        crate::db::sync::quote_ident(driver, name)
    }

    /// SQL リテラルエスケープ (`db::data_diff::sql_literal`)。上と同じ理由の
    /// ラッパー (#880)。
    pub fn sql_literal(driver: DriverKind, value: &Value) -> String {
        crate::db::data_diff::sql_literal(driver, value)
    }

    /// 楽観ロックの旧値述語 (`commands::bulk_write::old_predicate`)。行同定 WHERE の
    /// 実装横断ゴールデン (`tests/sql_quoting_golden.rs`、#1870) が使う薄いラッパー。
    pub fn bulk_old_predicate(
        driver: DriverKind,
        column: &str,
        old: &BulkOldValue,
    ) -> Result<String, String> {
        crate::commands::bulk_write::old_predicate(driver, column, old).map_err(|e| e.to_string())
    }

    /// 行同定の WHERE 条件 (`commands::bulk_write::row_condition`)。上と同じ用途 (#1870)。
    pub fn bulk_row_condition(driver: DriverKind, pk_columns: &[String], key: &[Value]) -> String {
        crate::commands::bulk_write::row_condition(driver, pk_columns, key)
    }
    // サーバ機能系コマンドの State なしコア (#881)。`inspector` / `server` /
    // `process` は env ゲートの MySQL/PostgreSQL 統合テストでしか実行されず、
    // Windows ジョブや env 無しのローカル `cargo test` (SQLite のみ) では
    // コマンド境界が一度も走らなかった。常時実走の `tests/sqlite_integration.rs`
    // から SQLite 短絡パス (非対応エラー / 縮退レスポンス) とセッション未検出の
    // 経路を駆動できるよう、ここでピンポイントに公開する。
    pub use crate::commands::bulk_capture::{BulkCaptureConfig, BulkCaptureOutcome};
    pub use crate::commands::bulk_write::{
        BulkOldValue, BulkSetColumn, BulkSetValue, BulkUpdateGroup, BulkWriteOptions,
        BulkWriteOutcome, ChunkedDmlBatchResult, ChunkedDmlOperation, InsertRowsResult,
    };
    pub use crate::commands::connection::{health_probe_all_inner, HealthProbeStatus};
    pub use crate::commands::deadlock::analyze_deadlock_inner;
    pub use crate::commands::inspector::{
        query_stats_support_inner, sample_live_queries_inner, sample_statement_delta_inner,
        start_statement_recording_inner,
    };
    pub use crate::commands::process::{get_process_query_inner, list_processes_inner};
    pub use crate::commands::profile::{profile_column_inner, profile_table_inner};
    pub use crate::commands::server::{
        get_replication_status_inner, server_info_inner, server_metrics_inner,
        sqlite_maintenance_inner,
    };

    /// スキーマ比較の本体 (インデックス・外部キーの差分、SQLite の再作成コンテキスト込み)。
    pub async fn compare_schema_via_core(
        source: &Connection,
        source_database: &str,
        target: &Connection,
        target_database: &str,
    ) -> crate::error::Result<SchemaDiff> {
        crate::commands::diff::compare_schema_core(source, source_database, target, target_database)
            .await
    }

    /// データ比較の本体 (ドライバをまたぐ比較の正規化込み, #1869)。
    #[allow(clippy::too_many_arguments)]
    pub async fn compare_table_data_via_core(
        source: &Connection,
        source_database: &str,
        target: &Connection,
        target_database: &str,
        source_table: &str,
        target_table: &str,
        limit: Option<usize>,
        all_rows: bool,
        ignore_columns: Option<Vec<String>>,
        column_mapping: Option<std::collections::HashMap<String, String>>,
    ) -> crate::error::Result<(DataDiff, Vec<crate::db::cross_compare::NormalizedColumn>)> {
        crate::commands::diff::compare_table_data_core(
            source,
            source_database,
            target,
            target_database,
            source_table,
            target_table,
            limit,
            all_rows,
            ignore_columns,
            column_mapping,
        )
        .await
    }

    pub async fn connect(opts: &DbConnectOptions) -> crate::error::Result<Connection> {
        Connection::connect(opts).await
    }

    /// Builds a [`Session`] around a live connection for integration tests, so
    /// they can register it in an [`AppState`] and drive the real query
    /// commands. `skip_history` is forced on to keep tests from touching the
    /// on-disk history database.
    pub fn make_session(
        id: &str,
        conn: Connection,
        opts: DbConnectOptions,
        read_only: bool,
    ) -> Session {
        Session {
            id: id.to_string(),
            profile_id: None,
            secret_profile_id: None,
            conn,
            connect_options: opts,
            read_only,
            emergency_write: std::sync::atomic::AtomicBool::new(false),
            skip_history: true,
            reconnect_ssh: None,
            reconnect_ssm: None,
            _tunnel: None,
            _ssm_keepalive_stop: None,
            local_temp_file: None,
            schema_cache: crate::cache::SchemaCache::default(),
            query_cache: crate::cache::QueryResultCache::default(),
            health_version: Default::default(),
            inspector: Default::default(),
        }
    }

    /// [`make_session`] の履歴を残す版 (`skip_history = false`)。DML の記録をローカルの
    /// フライトレコーダへ永続化させたいテスト用 (#1626)。
    pub fn make_recording_session(id: &str, conn: Connection, opts: DbConnectOptions) -> Session {
        let mut s = make_session(id, conn, opts, false);
        s.skip_history = false;
        s
    }

    /// `preview_flight_batch` の中核を Tauri ランタイム無しで駆動する (#1626)。
    pub async fn preview_flight_batch_via_command(
        state: &AppState,
        session_id: &str,
        batch_id: &str,
        redo: bool,
    ) -> crate::error::Result<crate::commands::flight_recorder::UndoBatchPreviewResponse> {
        let (plan, records) =
            crate::commands::flight_recorder::plan_batch(state, session_id, batch_id, false, redo)
                .await?;
        Ok(crate::commands::flight_recorder::UndoBatchPreviewResponse {
            statements: plan.statements,
            conflicts: plan.conflicts,
            warnings: plan.warnings,
            record_ids: records.iter().map(|r| r.id).collect(),
        })
    }

    /// `apply_flight_batch` の中核を Tauri ランタイム無しで駆動する (#1626)。
    pub async fn apply_flight_batch_via_command(
        state: &AppState,
        session_id: &str,
        batch_id: &str,
        force: bool,
        redo: bool,
    ) -> crate::error::Result<crate::commands::flight_recorder::UndoOutcome> {
        crate::commands::flight_recorder::apply_flight_batch_inner(
            state,
            session_id.to_string(),
            batch_id.to_string(),
            force,
            redo,
        )
        .await
    }

    /// バッチの記録をストアから直接読む (テスト用, #1626)。
    pub async fn flight_batch_records_for_tests(
        batch_id: &str,
    ) -> crate::error::Result<Vec<crate::flight_recorder::WriteCaptureRecord>> {
        crate::flight_recorder::store::list_batch(batch_id).await
    }

    /// 複数の SELECT を 1 つの xlsx ブックへ書き出す (`export_tables_xlsx` の中核, #1624)。
    /// `sheets` は `(シート名の元, SELECT 文)`。書き出したバイト数と全シート通算の行数を返す。
    pub async fn export_workbook_via_command(
        session: &Session,
        sheets: &[(&str, &str)],
        path: &str,
    ) -> crate::error::Result<(u64, u64)> {
        let prepared = sheets
            .iter()
            .map(|(name, sql)| crate::commands::export::PreparedSheet::for_test(name, sql))
            .collect();
        let outcome = crate::commands::export::run_export_workbook(
            session,
            None,
            prepared,
            path,
            100,
            100,
            |_| {},
        )
        .await?;
        Ok((outcome.bytes, outcome.rows))
    }

    /// Drives the `set_emergency_mode` IPC command's core path (session lookup
    /// + read-only precondition + flag flip) without a Tauri runtime.
    pub async fn set_emergency_mode_via_command(
        state: &AppState,
        session_id: &str,
        enabled: bool,
    ) -> crate::error::Result<()> {
        crate::commands::query::set_emergency_mode_inner(state, session_id, enabled).await
    }

    /// Drives the `reconnect` IPC command's core path (session lookup + in-place
    /// transport rebuild + same-id swap) without a Tauri runtime (#712).
    pub async fn reconnect_via_command(
        state: &AppState,
        session_id: &str,
        force: bool,
    ) -> crate::error::Result<()> {
        crate::commands::connection::reconnect_inner(state, session_id, force).await
    }

    /// Drives the `run_query` IPC command's core path (session lookup +
    /// read-only guard + execute) without a Tauri runtime.
    pub async fn run_query_via_command(
        state: &AppState,
        session_id: &str,
        sql: &str,
        database: Option<&str>,
    ) -> crate::error::Result<QueryResult> {
        crate::commands::query::run_query_inner(state, session_id, sql, database).await
    }

    /// ストリーミング実行 (`spawn_query_stream`) が書き込み成功後に呼ぶキャッシュ
    /// invalidate (#1220)。`AppHandle` / `Channel` が要るため経路そのものは統合テスト
    /// から駆動できないので、共通ヘルパを直接叩いて配線を固定する。
    pub async fn invalidate_caches_after_stream_success(session: &Session, sql: &str) {
        crate::commands::query::invalidate_caches_after_success(session, sql, None).await
    }

    /// Drives the `run_assertion` IPC command's core path (#742): rule → SQL
    /// conversion for the session's driver, then the always-read-only lookup
    /// path (timeout, no history, no result cache) and pass/fail evaluation.
    pub async fn run_assertion_via_command(
        state: &AppState,
        session_id: &str,
        assertion: &crate::assertions::Assertion,
        database: Option<&str>,
        query_timeout_secs: Option<u64>,
    ) -> crate::error::Result<crate::commands::assertions::AssertionOutcome> {
        crate::commands::assertions::run_assertion_with(
            state,
            session_id,
            assertion,
            database,
            query_timeout_secs,
        )
        .await
    }

    /// Drives the `suggest_accepted_values` IPC command's core path (#1621): the
    /// DISTINCT query runs through the read-only lookup route.
    pub async fn suggest_accepted_values_via_command(
        state: &AppState,
        session_id: &str,
        schema: Option<&str>,
        table: &str,
        column: &str,
        database: Option<&str>,
    ) -> crate::error::Result<AcceptedValuesCandidates> {
        crate::commands::assertions::suggest_accepted_values_with(
            state,
            session_id,
            schema,
            table,
            column,
            database,
            Some(10),
        )
        .await
    }

    /// Drives the `run_lookup_query` IPC command's core path (#1067): the
    /// always-on read-only guard, the row cap and the timeout.
    pub async fn run_lookup_query_via_command(
        state: &AppState,
        session_id: &str,
        sql: &str,
        database: Option<&str>,
        query_timeout_secs: Option<u64>,
        row_cap: Option<u32>,
    ) -> crate::error::Result<QueryResult> {
        crate::commands::query::run_lookup_query_inner(
            state,
            session_id,
            sql,
            database,
            query_timeout_secs,
            row_cap,
        )
        .await
    }

    /// Drives the `run_query_transaction` IPC command's core path, exercising
    /// the per-statement read-only guard.
    pub async fn run_query_transaction_via_command(
        state: &AppState,
        session_id: &str,
        statements: Vec<String>,
        database: Option<&str>,
    ) -> crate::error::Result<QueryResult> {
        crate::commands::query::run_query_transaction_inner(
            state,
            session_id.to_string(),
            statements,
            database.map(str::to_string),
        )
        .await
    }

    /// Drives the `run_in_transaction` IPC command's core path (session lookup,
    /// read-only guard, execute-in-transaction, cache invalidation) without a
    /// Tauri runtime (#1097's Query Result Cache eager-invalidate path — see
    /// `commands::query::run_in_transaction_inner`'s doc comment).
    pub async fn run_in_transaction_via_command(
        state: &AppState,
        session_id: &str,
        sql: &str,
    ) -> crate::error::Result<QueryResult> {
        crate::commands::query::run_in_transaction_inner(state, session_id, sql).await
    }

    /// SAVEPOINT 系 3 コマンドのコア経路 (#1418)。`op` は "create" / "rollback_to" / "release"。
    pub async fn savepoint_via_command(
        state: &AppState,
        session_id: &str,
        name: &str,
        op: &str,
    ) -> crate::error::Result<()> {
        use crate::commands::query::SavepointOp;
        let op = match op {
            "create" => SavepointOp::Create,
            "rollback_to" => SavepointOp::RollbackTo,
            "release" => SavepointOp::Release,
            other => {
                return Err(crate::error::AppError::InvalidInput(format!(
                    "unknown savepoint op: {other}"
                )))
            }
        };
        crate::commands::query::savepoint_inner(state, session_id, name, op).await
    }

    /// ファイル → 新規テーブル作成 → ロードの経路 (#985) を Tauri ランタイム無しで
    /// 駆動する。`import_csv` と同じ検証 (read_only ガード・新規テーブル定義) を
    /// 掛けてから同じコア (`run_import_core`) を走らせる。引数は IPC と同じ JSON
    /// 形 (camelCase) で受け、ワイヤ形のデシリアライズも一緒に検証する。
    /// 戻り値: `Ok(Ok(挿入行数))` / abort モードの行エラーは `Ok(Err(msg))`。
    /// `probe_cell_blob` の本体を、IPC と同じ JSON 形のキーで統合テストから駆動する (#1258)。
    pub async fn probe_cell_blob_via_session(
        session: &Session,
        database: Option<&str>,
        table: &str,
        column: &str,
        key: serde_json::Value,
    ) -> crate::error::Result<Option<crate::commands::cell_blob::CellBlobProbe>> {
        let key = parse_cell_key(key)?;
        crate::commands::cell_blob::probe_blob(session, database, table, column, &key).await
    }

    /// `fetch_cell_bytes` / `save_cell_to_file` が共有する生バイト取得 (NULL は `None`)。
    pub async fn fetch_cell_blob_via_session(
        session: &Session,
        database: Option<&str>,
        table: &str,
        column: &str,
        key: serde_json::Value,
    ) -> crate::error::Result<Option<Vec<u8>>> {
        let key = parse_cell_key(key)?;
        crate::commands::cell_blob::fetch_cell_blob(session, database, table, column, &key).await
    }

    /// `save_cells_to_folder` の本体を、IPC と同じ JSON 形の `keys` (行ごとの主キー配列) で
    /// 統合テストから駆動する (#1539)。
    pub async fn save_cells_to_folder_via_session(
        session: &Session,
        database: Option<&str>,
        table: &str,
        column: &str,
        keys: serde_json::Value,
        folder: &str,
    ) -> crate::error::Result<crate::commands::cell_blob::BlobFolderSaveResult> {
        let keys: Vec<Vec<crate::commands::cell_blob::CellKeyPart>> = serde_json::from_value(keys)
            .map_err(|e| crate::error::AppError::InvalidInput(e.to_string()))?;
        crate::commands::cell_blob::save_cells_to_folder_inner(
            session, database, table, column, &keys, folder, false,
        )
        .await
    }

    /// [`save_cells_to_folder_via_session`] の対応表 (`manifest.csv`) 付き版 (#1624)。
    pub async fn save_cells_to_folder_with_manifest_via_session(
        session: &Session,
        database: Option<&str>,
        table: &str,
        column: &str,
        keys: serde_json::Value,
        folder: &str,
    ) -> crate::error::Result<crate::commands::cell_blob::BlobFolderSaveResult> {
        let keys: Vec<Vec<crate::commands::cell_blob::CellKeyPart>> = serde_json::from_value(keys)
            .map_err(|e| crate::error::AppError::InvalidInput(e.to_string()))?;
        crate::commands::cell_blob::save_cells_to_folder_inner(
            session, database, table, column, &keys, folder, true,
        )
        .await
    }

    fn parse_cell_key(
        key: serde_json::Value,
    ) -> crate::error::Result<Vec<crate::commands::cell_blob::CellKeyPart>> {
        serde_json::from_value(key).map_err(|e| crate::error::AppError::InvalidInput(e.to_string()))
    }

    pub async fn import_file_via_command(
        session: &Session,
        database: Option<&str>,
        table: &str,
        path: &str,
        options: serde_json::Value,
        mapping: serde_json::Value,
        create_table: Option<serde_json::Value>,
    ) -> crate::error::Result<std::result::Result<u64, String>> {
        let bad = |e: serde_json::Error| crate::error::AppError::InvalidInput(e.to_string());
        let options = serde_json::from_value(options).map_err(bad)?;
        let mapping = serde_json::from_value(mapping).map_err(bad)?;
        let create_table = match create_table {
            Some(v) => Some(serde_json::from_value(v).map_err(bad)?),
            None => None,
        };
        crate::commands::import::import_file_for_test(
            session,
            database.map(str::to_string),
            table.to_string(),
            path.to_string(),
            options,
            mapping,
            create_table,
        )
        .await
    }

    /// `preview_create_table_ddl` IPC と同じ DDL 生成 (#985)。
    pub fn render_create_table(
        driver: DriverKind,
        table: &str,
        columns: serde_json::Value,
    ) -> crate::error::Result<String> {
        let columns: Vec<crate::db::create_table::NewColumn> = serde_json::from_value(columns)
            .map_err(|e| crate::error::AppError::InvalidInput(e.to_string()))?;
        crate::db::create_table::render_create_table(driver, table, &columns)
    }

    /// The read-only guard the `import_csv` IPC command applies before any CSV
    /// rows reach the driver.
    pub fn ensure_import_writable(session: &Session) -> crate::error::Result<()> {
        crate::commands::import::ensure_import_writable(session)
    }

    /// Drives the captured-write core path (session lookup + read-only guard +
    /// capture + history recording) without a Tauri runtime (#735). Production
    /// reaches the same core through `run_query_stream({ capture: true })`
    /// (#907 removed the unused non-streaming IPC command).
    pub async fn run_captured_write_via_command(
        state: &AppState,
        session_id: &str,
        sql: &str,
        database: Option<&str>,
        row_cap: Option<u32>,
        retention_days: Option<u32>,
    ) -> crate::error::Result<crate::commands::flight_recorder::CapturedWriteResponse> {
        crate::commands::flight_recorder::run_captured_write_inner(
            state,
            session_id.to_string(),
            sql.to_string(),
            database.map(str::to_string),
            row_cap,
            retention_days,
        )
        .await
    }

    /// 記録つき書き込みの実行コア (`run_captured_write`) を、クエリタイムアウト付きで直接
    /// 叩く (#1536)。永続化 (フライトレコーダーのストア) と履歴は経由しない。返り値は
    /// `(rows_affected, capturable)`。タイムアウトすれば `AppError::Timeout`、その場合は
    /// トランザクションがロールバックされ書き込みは残らない。
    pub async fn run_captured_write_with_timeout(
        state: &AppState,
        session_id: &str,
        sql: &str,
        row_cap: usize,
        timeout_secs: u64,
    ) -> crate::error::Result<(u64, bool)> {
        let session = state
            .get(session_id)
            .await
            .ok_or_else(|| crate::error::AppError::SessionNotFound(session_id.to_string()))?;
        let (result, capture) = crate::commands::query::run_captured_write(
            session,
            sql.to_string(),
            None,
            row_cap,
            Some(timeout_secs),
        )
        .await?;
        Ok((result.rows_affected, capture.capturable))
    }

    /// Drives the `undo_flight_record` IPC command's core path without a
    /// Tauri runtime (#735).
    pub async fn undo_flight_record_via_command(
        state: &AppState,
        session_id: &str,
        id: i64,
        force: bool,
    ) -> crate::error::Result<crate::commands::flight_recorder::UndoOutcome> {
        crate::commands::flight_recorder::undo_flight_record_inner(
            state,
            session_id.to_string(),
            id,
            force,
        )
        .await
    }

    /// Drives the `preview_undo` IPC command's core path without a Tauri
    /// runtime (#735).
    pub async fn preview_undo_via_command(
        state: &AppState,
        session_id: &str,
        id: i64,
    ) -> crate::error::Result<crate::commands::flight_recorder::UndoPreviewResponse> {
        let (plan, _record) =
            crate::commands::flight_recorder::plan_undo(state, session_id, id, false).await?;
        Ok(crate::commands::flight_recorder::UndoPreviewResponse {
            statements: plan.statements,
            conflicts: plan.conflicts,
            warnings: plan.warnings,
        })
    }

    /// Drives the `redo_flight_record` IPC command's core path without a
    /// Tauri runtime (#1536).
    pub async fn redo_flight_record_via_command(
        state: &AppState,
        session_id: &str,
        id: i64,
        force: bool,
    ) -> crate::error::Result<crate::commands::flight_recorder::UndoOutcome> {
        crate::commands::flight_recorder::redo_flight_record_inner(
            state,
            session_id.to_string(),
            id,
            force,
        )
        .await
    }

    /// Lists flight-recorder captures directly against the store, for tests
    /// that need to find a capture's id after `run_captured_write_via_command`.
    pub async fn list_flight_records_for_tests(
        profile_id: Option<&str>,
    ) -> crate::error::Result<Vec<crate::flight_recorder::WriteCaptureSummary>> {
        crate::flight_recorder::store::list(profile_id, 100).await
    }

    /// Drives the `bulk_update_cells` IPC command's core path (session lookup +
    /// statement generation + the `run_query_transaction` read-only guard /
    /// history / cache handling) without a Tauri runtime (#1259).
    pub async fn bulk_update_cells_via_command(
        state: &AppState,
        session_id: &str,
        database: Option<&str>,
        table: &str,
        pk_columns: Vec<String>,
        groups: Vec<BulkUpdateGroup>,
        extra_statements: Vec<String>,
    ) -> crate::error::Result<QueryResult> {
        // 既存テスト用の薄いラッパー: 超過はそのままエラーにして Applied の結果だけ返す。
        match bulk_update_cells_outcome_via_command(
            state,
            session_id,
            database,
            table,
            pk_columns,
            groups,
            extra_statements,
            BulkWriteOptions::default(),
        )
        .await?
        {
            BulkWriteOutcome::Applied { result, .. } => Ok(result),
            other => Err(crate::error::AppError::InvalidInput(format!(
                "bulk write was not applied: {other:?}"
            ))),
        }
    }

    /// [`bulk_update_cells_via_command`] の結果を判別して返す版 (#1777)。想定行数の超過
    /// (ロールバック) をエラーにせず `BulkWriteOutcome` で受け、`options` で承認も渡せる。
    #[allow(clippy::too_many_arguments)]
    pub async fn bulk_update_cells_outcome_via_command(
        state: &AppState,
        session_id: &str,
        database: Option<&str>,
        table: &str,
        pk_columns: Vec<String>,
        groups: Vec<BulkUpdateGroup>,
        extra_statements: Vec<String>,
        options: BulkWriteOptions,
    ) -> crate::error::Result<BulkWriteOutcome> {
        crate::commands::bulk_write::bulk_update_cells_inner(
            state,
            session_id.to_string(),
            database.map(str::to_string),
            table.to_string(),
            pk_columns,
            groups,
            extra_statements,
            options,
        )
        .await
    }

    /// チャンク分割 DML (#2020) の 1 バッチ実行のコア経路。
    #[allow(clippy::too_many_arguments)]
    pub async fn run_chunked_dml_batch_via_command(
        state: &AppState,
        session_id: &str,
        database: Option<&str>,
        table: &str,
        operation: ChunkedDmlOperation,
        where_clause: &str,
        batch_size: u32,
        capture_enabled: bool,
    ) -> crate::error::Result<ChunkedDmlBatchResult> {
        crate::commands::bulk_write::run_chunked_dml_batch_inner(
            state,
            session_id.to_string(),
            database.map(str::to_string),
            table.to_string(),
            operation,
            where_clause.to_string(),
            batch_size,
            capture_enabled,
            None,
        )
        .await
    }

    /// 上限つき記録つき書き込み (`run_captured_write_bounded_inner`、#2020)。`None` は記録を辞退する文
    /// (何も実行していない)。
    pub async fn run_captured_write_bounded_via_command(
        state: &AppState,
        session_id: &str,
        sql: &str,
        database: Option<&str>,
        row_cap: u32,
        max_rows: u64,
    ) -> crate::error::Result<Option<crate::commands::flight_recorder::CapturedWriteResponse>> {
        use crate::commands::flight_recorder::BoundedCaptureResponse;
        Ok(
            match crate::commands::flight_recorder::run_captured_write_bounded_inner(
                state,
                session_id.to_string(),
                sql.to_string(),
                database.map(str::to_string),
                row_cap,
                None,
                max_rows,
            )
            .await?
            {
                BoundedCaptureResponse::Declined(_) => None,
                BoundedCaptureResponse::Done(r) => Some(r),
            },
        )
    }

    /// チャンク分割 DML の SQL 生成 (`db::chunked_dml::build_chunk_sql`)。成功は SQL、拒否は
    /// 理由コード (`ChunkedDmlError::code`)。実装横断ゴールデン (`tests/chunked_dml_golden.rs`) が使う。
    pub fn chunked_dml_sql(
        driver: DriverKind,
        database: Option<&str>,
        table: &str,
        set_clause: Option<&str>,
        where_clause: &str,
        batch_size: u32,
        row_key: &str,
    ) -> Result<String, String> {
        use crate::db::chunked_dml::{build_chunk_sql, ChunkedOp};
        let op = match set_clause {
            Some(s) => ChunkedOp::Update {
                set_clause: s.to_string(),
            },
            None => ChunkedOp::Delete,
        };
        build_chunk_sql(
            driver,
            database,
            table,
            &op,
            where_clause,
            batch_size,
            row_key,
        )
        .map_err(|e| e.code().to_string())
    }

    /// WHERE / SET 断片の字句検査 (`db::chunked_dml::validate_fragment`)。通れば `Ok`、拒否は理由コード。
    /// 実装横断ゴールデン (`tests/chunked_dml_golden.rs`) が使う。
    pub fn chunked_dml_validate_fragment(driver: DriverKind, frag: &str) -> Result<(), String> {
        crate::db::chunked_dml::validate_fragment(driver, frag).map_err(|e| e.code().to_string())
    }

    /// 対象件数 SELECT の生成 (`db::chunked_dml::build_count_sql`)。
    pub fn chunked_dml_count_sql(
        driver: DriverKind,
        database: Option<&str>,
        table: &str,
        where_clause: &str,
    ) -> Result<String, String> {
        crate::db::chunked_dml::build_count_sql(driver, database, table, where_clause)
            .map_err(|e| e.code().to_string())
    }

    /// Drives the `insert_generated_rows` IPC command's core path without a
    /// Tauri runtime (#1259).
    pub async fn insert_generated_rows_via_command(
        state: &AppState,
        session_id: &str,
        database: Option<&str>,
        table: &str,
        columns: &[String],
        rows: &[Vec<serde_json::Value>],
    ) -> crate::error::Result<InsertRowsResult> {
        crate::commands::bulk_write::insert_generated_rows_inner(
            state,
            session_id,
            database.map(str::to_string),
            table,
            columns,
            rows,
            None,
        )
        .await
    }

    /// `insert_generated_rows` の新規テーブル作成付き経路 (#2066)。`create_table` は
    /// フロントが送る JSON (`[{name, type, primaryKey?}]`) をそのまま受ける。
    pub async fn insert_generated_rows_new_table_via_command(
        state: &AppState,
        session_id: &str,
        database: Option<&str>,
        table: &str,
        columns: &[String],
        rows: &[Vec<serde_json::Value>],
        create_table: serde_json::Value,
    ) -> crate::error::Result<InsertRowsResult> {
        let create: Vec<crate::db::create_table::NewColumn> = serde_json::from_value(create_table)
            .map_err(|e| crate::error::AppError::InvalidInput(e.to_string()))?;
        crate::commands::bulk_write::insert_generated_rows_inner(
            state,
            session_id,
            database.map(str::to_string),
            table,
            columns,
            rows,
            Some(&create),
        )
        .await
    }

    /// Drives the `kill_processes` IPC command's core path (session lookup +
    /// read-only guard + driver kill) without a Tauri runtime.
    pub async fn kill_processes_via_command(
        state: &AppState,
        session_id: &str,
        process_ids: &[i64],
        statement_only: bool,
    ) -> crate::error::Result<KillProcessesResult> {
        crate::commands::process::kill_processes_inner(
            state,
            session_id,
            process_ids,
            statement_only,
        )
        .await
    }

    /// Drives the full schema-comparison path (`commands::diff`) without Tauri:
    /// collects both sides' table / column metadata from live connections and
    /// runs the pure diff. Lets integration tests verify real introspection
    /// feeds the diff correctly, not just the pure function in isolation.
    pub async fn compare_schemas(
        source: &Connection,
        source_db: &str,
        target: &Connection,
        target_db: &str,
    ) -> crate::error::Result<SchemaDiff> {
        let s = crate::commands::diff::collect_table_columns(source, source_db).await?;
        let t = crate::commands::diff::collect_table_columns(target, target_db).await?;
        Ok(compute_schema_diff(
            source.driver_kind(),
            target.driver_kind(),
            &s,
            &t,
        ))
    }

    /// Drives the `refresh_schema_cache` IPC command's core path (session
    /// lookup + `SchemaCache::invalidate_all`) without a Tauri runtime (#1097),
    /// so integration tests can exercise the explicit-Refresh path the same
    /// way the frontend's Schema Browser refresh button does.
    pub async fn refresh_schema_cache_via_command(
        state: &AppState,
        session_id: &str,
    ) -> crate::error::Result<()> {
        crate::commands::schema::refresh_schema_cache_inner(state, session_id).await
    }

    /// `load_schema_tree` / `open_table` / `open_tables` の本体 (#1263)。Tauri の
    /// `State` なしでコマンド層 (セッション解決 + 並行取得 + キャッシュ経由) を駆動する。
    pub use crate::commands::schema_tree::{SchemaTree, SchemaTreeDatabase, SchemaTreeTable};
    pub use crate::commands::table_open::{table_select_sql, OpenTableEntry, OpenTableResult};

    /// SQLite のプールの物理接続を `n` 本同時に保持して `sql` を実行する (#2129 の統合テスト用)。
    pub async fn sqlite_execute_on_n_connections(
        conn: &crate::db::Connection,
        sql: &str,
        n: usize,
    ) -> crate::error::Result<Vec<crate::db::types::QueryResult>> {
        match conn {
            crate::db::Connection::Sqlite(c) => c.execute_on_n_connections(sql, n).await,
            _ => Err(crate::error::AppError::InvalidInput(
                "not a SQLite connection".into(),
            )),
        }
    }

    pub async fn load_schema_tree_via_command(
        state: &AppState,
        session_id: &str,
        open_dbs: Vec<String>,
        open_table_keys: Vec<String>,
    ) -> crate::error::Result<SchemaTree> {
        let session = state
            .get(session_id)
            .await
            .ok_or_else(|| crate::error::AppError::SessionNotFound(session_id.to_string()))?;
        crate::commands::schema_tree::load_schema_tree_inner(&session, open_dbs, open_table_keys)
            .await
    }

    pub async fn open_table_via_command(
        state: &AppState,
        session_id: &str,
        database: &str,
        table: &str,
        limit: u64,
        with_estimate: bool,
    ) -> crate::error::Result<OpenTableResult> {
        let session = state
            .get(session_id)
            .await
            .ok_or_else(|| crate::error::AppError::SessionNotFound(session_id.to_string()))?;
        crate::commands::table_open::open_table_inner(
            &session,
            database,
            table,
            limit,
            with_estimate,
        )
        .await
    }

    pub async fn open_tables_via_command(
        state: &AppState,
        session_id: &str,
        tables: Vec<(String, String)>,
        limit: u64,
    ) -> crate::error::Result<Vec<OpenTableEntry>> {
        let session = state
            .get(session_id)
            .await
            .ok_or_else(|| crate::error::AppError::SessionNotFound(session_id.to_string()))?;
        Ok(crate::commands::table_open::open_tables_inner(&session, tables, limit).await)
    }

    /// Drives the `apply_sync_sql` IPC command's core path (session lookup +
    /// read-only guard + empty-statement guard + transactional apply) without a
    /// Tauri runtime, so integration tests can verify the destructive-write
    /// guards actually fire on the command layer (not just the pure generator).
    pub async fn apply_sync_sql_via_command(
        state: &AppState,
        session_id: &str,
        database: Option<&str>,
        statements: Vec<String>,
    ) -> crate::error::Result<u64> {
        crate::commands::sync::apply_sync_sql_inner(
            state,
            session_id.to_string(),
            database.map(str::to_string),
            statements,
        )
        .await
    }

    /// `apply_sqlite_table_rebuild` の中核を Tauri ランタイム無しで駆動する (#1888)。
    pub async fn apply_sqlite_table_rebuild_via_command(
        state: &AppState,
        session_id: &str,
        database: Option<&str>,
        statements: Vec<String>,
    ) -> crate::error::Result<u64> {
        crate::commands::sync::apply_sqlite_table_rebuild_inner(
            state,
            session_id.to_string(),
            database.map(str::to_string),
            statements,
        )
        .await
    }

    /// 履歴ストアを SQL 文字列で検索する (#1888 の履歴記録テスト用)。
    pub async fn search_history_via_store(search: &str) -> Vec<HistoryEntry> {
        crate::history::store::list(None, 50, Some(search), None, None, None)
            .await
            .unwrap_or_default()
    }

    /// Drives the `apply_privilege_sql` IPC command's core path (session
    /// lookup + read-only guard + empty-statement guard + transactional
    /// apply) without a Tauri runtime, mirroring
    /// [`apply_sync_sql_via_command`].
    pub async fn apply_privilege_sql_via_command(
        state: &AppState,
        session_id: &str,
        database: Option<&str>,
        statements: Vec<String>,
    ) -> crate::error::Result<u64> {
        crate::commands::privileges::apply_privilege_sql_inner(
            state,
            session_id.to_string(),
            database.map(str::to_string),
            statements,
        )
        .await
    }

    /// Drives the `create_sandbox` IPC command's core path without a Tauri
    /// runtime (#747).
    #[allow(clippy::too_many_arguments)]
    pub async fn create_sandbox_via_command(
        state: &AppState,
        source_session_id: &str,
        source_database: Option<&str>,
        name: &str,
        tables: Vec<String>,
        include_related: bool,
        row_limit: Option<u64>,
    ) -> crate::error::Result<SandboxCreateResponse> {
        create_sandbox_with_filters_via_command(
            state,
            source_session_id,
            source_database,
            name,
            tables
                .into_iter()
                .map(|name| SandboxTableSpec { name, filter: None })
                .collect(),
            include_related,
            row_limit,
        )
        .await
    }

    /// 表ごとの抽出条件つき版 (#1625)。
    #[allow(clippy::too_many_arguments)]
    pub async fn create_sandbox_with_filters_via_command(
        state: &AppState,
        source_session_id: &str,
        source_database: Option<&str>,
        name: &str,
        tables: Vec<SandboxTableSpec>,
        include_related: bool,
        row_limit: Option<u64>,
    ) -> crate::error::Result<SandboxCreateResponse> {
        crate::commands::sandbox::create_sandbox_inner(
            state,
            source_session_id.to_string(),
            source_database.map(str::to_string),
            name.to_string(),
            tables,
            include_related,
            row_limit,
        )
        .await
    }

    /// Drives the `discard_sandbox` IPC command's core path without a Tauri
    /// runtime (#747).
    pub async fn discard_sandbox_via_command(
        state: &AppState,
        sandbox_id: &str,
        session_id: Option<&str>,
    ) -> crate::error::Result<()> {
        crate::commands::sandbox::discard_sandbox_inner(
            state,
            sandbox_id.to_string(),
            session_id.map(str::to_string),
        )
        .await
    }

    /// Drives the `sandbox_table_diff` IPC command's core path without a
    /// Tauri runtime (#747).
    #[allow(clippy::too_many_arguments)]
    pub async fn sandbox_table_diff_via_command(
        state: &AppState,
        sandbox_id: &str,
        sandbox_session_id: &str,
        table: &str,
        source_session_id: Option<&str>,
        limit: Option<usize>,
    ) -> crate::error::Result<SandboxTableDiffResult> {
        crate::commands::sandbox::sandbox_table_diff_inner(
            state,
            sandbox_id.to_string(),
            sandbox_session_id.to_string(),
            table.to_string(),
            source_session_id.map(str::to_string),
            limit,
        )
        .await
    }

    /// Drives the `sandbox_schema_diff` IPC command's core path without a
    /// Tauri runtime (#747).
    pub async fn sandbox_schema_diff_via_command(
        state: &AppState,
        sandbox_id: &str,
        sandbox_session_id: &str,
        source_session_id: Option<&str>,
    ) -> crate::error::Result<SandboxSchemaDiffResult> {
        crate::commands::sandbox::sandbox_schema_diff_inner(
            state,
            sandbox_id.to_string(),
            sandbox_session_id.to_string(),
            source_session_id.map(str::to_string),
        )
        .await
    }

    /// Drives the `sandbox_advance_base` IPC command's core path without a
    /// Tauri runtime (#747).
    pub async fn sandbox_advance_base_via_command(
        state: &AppState,
        sandbox_id: &str,
        sandbox_session_id: &str,
        table: &str,
        diff_id: &str,
        skip_keys: Vec<Vec<Value>>,
        allow_delete: bool,
    ) -> crate::error::Result<()> {
        crate::commands::sandbox::sandbox_advance_base_inner(
            state,
            sandbox_id.to_string(),
            sandbox_session_id.to_string(),
            table.to_string(),
            diff_id.to_string(),
            skip_keys,
            allow_delete,
        )
        .await
    }

    /// Drives the `sandbox_reset_table` IPC command's core path without a
    /// Tauri runtime (#1539).
    pub async fn sandbox_reset_table_via_command(
        state: &AppState,
        sandbox_id: &str,
        sandbox_session_id: &str,
        table: &str,
    ) -> crate::error::Result<u64> {
        crate::commands::sandbox::sandbox_reset_table_inner(
            state,
            sandbox_id.to_string(),
            sandbox_session_id.to_string(),
            table.to_string(),
        )
        .await
        .map(|r| r.restored_rows)
    }

    /// Drives the `generate_data_sync_sql` IPC command's core path (stored-diff
    /// lookup + optional skip-key filtering + rendering) without a Tauri
    /// runtime (#1259).
    pub fn generate_data_sync_sql_via_command(
        state: &AppState,
        diff_id: &str,
        allow_delete: bool,
        skip_keys: Option<&[Vec<Value>]>,
    ) -> crate::error::Result<SyncPlan> {
        generate_data_sync_sql_selected_via_command(
            state,
            diff_id,
            allow_delete,
            skip_keys,
            None,
            None,
        )
    }

    /// 種別・主キーで行を絞る版 (#1625)。
    pub fn generate_data_sync_sql_selected_via_command(
        state: &AppState,
        diff_id: &str,
        allow_delete: bool,
        skip_keys: Option<&[Vec<Value>]>,
        kinds: Option<&[RowStatus]>,
        only_keys: Option<&[Vec<Value>]>,
    ) -> crate::error::Result<SyncPlan> {
        crate::commands::sync::generate_data_sync_sql_inner(
            state,
            diff_id,
            allow_delete,
            &crate::commands::sync::DataSyncSelection {
                skip_keys,
                kinds,
                only_keys,
            },
        )
    }

    /// Releases stored diffs like the `release_data_diffs` command does (#1259).
    pub fn release_data_diffs_via_command(state: &AppState, ids: &[String]) {
        state.release_data_diffs(ids);
    }

    /// Lists every sandbox's non-secret metadata (`list_sandboxes` IPC's core;
    /// already Tauri-free so this just re-exports it for test symmetry).
    pub fn list_sandboxes_via_command() -> crate::error::Result<Vec<SandboxRecord>> {
        crate::commands::sandbox::list_sandboxes()
    }

    /// Drives the schema-health advisor's full command path
    /// (`commands::advisor`) without Tauri: collects table / column / index /
    /// foreign-key metadata and unused-index stats from a live connection and
    /// runs the pure rule engine. Lets integration tests verify real
    /// introspection feeds the advisor correctly.
    pub async fn analyze_schema_health(
        conn: &Connection,
        database: &str,
    ) -> crate::error::Result<SchemaHealthReport> {
        crate::commands::advisor::collect_and_analyze(conn, database).await
    }

    /// Runs `sql` against MySQL via the text protocol, for statements the
    /// prepared-statement protocol rejects (e.g. CREATE/DROP PROCEDURE).
    pub async fn mysql_exec_text(opts: &DbConnectOptions, sql: &str) -> crate::error::Result<()> {
        crate::db::mysql::exec_text_protocol(opts, sql).await
    }

    /// Naive parser for `mysql://user:password@host:port/database` used in tests.
    pub fn parse_mysql_url(url: &str) -> Option<DbConnectOptions> {
        parse_tcp_url(url, "mysql://", 3306, DriverKind::Mysql)
    }

    /// Naive parser for `postgres://user:password@host:port/database`.
    pub fn parse_postgres_url(url: &str) -> Option<DbConnectOptions> {
        parse_tcp_url(url, "postgres://", 5432, DriverKind::Postgres)
            .or_else(|| parse_tcp_url(url, "postgresql://", 5432, DriverKind::Postgres))
    }

    /// Build SQLite connect options from a filesystem path.
    pub fn sqlite_options(path: &str) -> DbConnectOptions {
        DbConnectOptions {
            host: String::new(),
            port: 0,
            user: String::new(),
            password: String::new(),
            database: None,
            driver: DriverKind::Sqlite,
            file_path: Some(path.to_string()),
            ssl_mode: None,
            ssl_root_cert: None,
            ssl_client_cert: None,
            ssl_client_key: None,
            init_sql: None,
            aws_iam: None,
            sqlite_attachments: Vec::new(),
            idle_in_tx_timeout_min: None,
            read_only: false,
        }
    }

    fn parse_tcp_url(
        url: &str,
        scheme: &str,
        default_port: u16,
        driver: DriverKind,
    ) -> Option<DbConnectOptions> {
        let rest = url.strip_prefix(scheme)?;
        let (creds, hostpart) = rest.split_once('@')?;
        let (user, password) = match creds.split_once(':') {
            Some((u, p)) => (u.to_string(), p.to_string()),
            None => (creds.to_string(), String::new()),
        };
        let (hostport, database) = match hostpart.split_once('/') {
            Some((hp, d)) => (
                hp,
                if d.is_empty() {
                    None
                } else {
                    Some(d.to_string())
                },
            ),
            None => (hostpart, None),
        };
        let (host, port) = match hostport.split_once(':') {
            Some((h, p)) => (h.to_string(), p.parse().ok()?),
            None => (hostport.to_string(), default_port),
        };
        Some(DbConnectOptions {
            host,
            port,
            user,
            password,
            database,
            driver,
            file_path: None,
            ssl_mode: None,
            ssl_root_cert: None,
            ssl_client_cert: None,
            ssl_client_key: None,
            init_sql: None,
            aws_iam: None,
            sqlite_attachments: Vec::new(),
            idle_in_tx_timeout_min: None,
            read_only: false,
        })
    }

    // `is_query_shape` の実装横断ゴールデンテスト (#971)。ストリーミング実行器が
    // fetch 経路 (結果セットを返す) と execute 経路 (rows_affected のみ) の
    // どちらを通すかを決める判定は、`is_read_only_sql` (#444) とは異なり
    // 共有関数ではなく sqlite/mysql/postgres の各モジュールにそれぞれ private
    // 関数として個別実装されている。3 実装が一致すべき境界ケースをこの下の
    // ディスパッチャ経由で `tests/query_shape_golden.rs` へ通す。各モジュール
    // 本体の関数は挙動を変えず `pub(crate)` へ引き上げただけ (`pub use` では
    // 再公開できないため、`quote_ident`/`sql_literal` と同じく薄いラッパー
    // 関数でここへ集約する)。

    /// `db::{driver}::is_query_shape` へディスパッチする。ストリーミング実行器
    /// の fetch/execute 経路振り分けそのものであり、判定ロジックはここでは
    /// 一切変更しない (3 モジュールの private 関数をそのまま呼ぶだけ)。
    pub fn is_query_shape(driver: DriverKind, sql: &str) -> bool {
        match driver {
            DriverKind::Mysql => crate::db::mysql::is_query_shape(sql),
            DriverKind::Postgres => crate::db::postgres::is_query_shape(sql),
            DriverKind::Sqlite => crate::db::sqlite::is_query_shape(sql),
        }
    }
}

use tracing_subscriber::{fmt, prelude::*, EnvFilter};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // ログ出力用フィルタ。NOTICE 捕捉 Layer (#1165) と独立させるため、グローバルでは
    // なく各出力 Layer に per-layer フィルタとして付ける (グローバルに掛けると
    // `sqlx=warn` が sqlx の NOTICE イベントを捕捉側からも隠してしまう)。
    let make_filter =
        || EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info,sqlx=warn"));

    // Tee events to stdout (terminal during `tauri dev`) and to a size-capped
    // file under the data dir that the Settings log viewer reads. The file layer
    // is dropped when no data dir is available, leaving stdout-only logging.
    let file_layer = logs::init().map(|writer| {
        fmt::layer()
            .with_ansi(false)
            .with_writer(writer)
            .with_filter(make_filter())
    });
    // sqlx (postgres) の NOTICE / WARNING を実行中の文へ紐づけて捕捉する (#1165)。
    let notice_layer =
        db::server_messages::NoticeCaptureLayer.with_filter(tracing_subscriber::filter::filter_fn(
            |meta| meta.target() == db::server_messages::NOTICE_TARGET,
        ));
    tracing_subscriber::registry()
        .with(
            fmt::layer()
                .with_writer(std::io::stdout)
                .with_filter(make_filter()),
        )
        .with(file_layer)
        .with(notice_layer)
        .init();

    tracing::info!(version = env!("CARGO_PKG_VERSION"), "noobDB starting");
    // パニックを noobdb.log に残す。配布ビルドでは標準エラーが見えず、異常終了の原因が
    // 何も残らなかった (接続後にウィンドウが消える不具合の調査)。
    logs::install_panic_hook();

    // ローカル横断クエリ (#740) の一時 DB は前回起動のセッション寿命に紐づくため、
    // 新しいプロセスの起動時点で前回分は必ず無効 — 異常終了で残った分をここで掃除する。
    commands::local::cleanup_stale_local_files();
    // ダンプ用の一時資格情報ファイル (`noobdb-dump-*.cnf`/`.pgpass`、平文の DB
    // パスワードを含む) も同じ理由で前回起動分は無効。通常は Drop で消えるが、
    // SIGKILL/OOM/クラッシュなど Drop を経由しない終了だと残ってしまうため、
    // 同じタイミング・同じベストエフォート方針で掃除する。
    commands::dump::cleanup_stale_dump_credential_files();

    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // 長時間クエリ完了時の OS デスクトップ通知 (#707)。フロントは
        // @tauri-apps/plugin-notification の JS API を直接呼ぶため、追加の
        // Tauri コマンド登録は不要 (capabilities に notification:default のみ追加)。
        .plugin(tauri_plugin_notification::init());

    // アプリ内自動更新 (#705)。updater / process はデスクトップ専用プラグインなので
    // desktop ターゲットのときだけ登録する (モバイル対応時にビルドが壊れないよう
    // Tauri 公式テンプレートと同じ cfg ガードを踏襲)。更新の検出/ダウンロード/適用は
    // フロント (`updater.ts`) が JS API で駆動し、ユーザ承認時のみ再起動する。
    #[cfg(desktop)]
    {
        builder = builder
            .plugin(tauri_plugin_updater::Builder::new().build())
            .plugin(tauri_plugin_process::init());
    }

    let result = builder
        .manage(state::AppState::default())
        // タスクスケジューラ (#730)。アプリ起動中のみ発火するバックグラウンド
        // Tokio タスクとして常駐する。状態は tasks.json / task_runs.sqlite の
        // ディスク上のみに持つため、AppState への追加は不要。
        .setup(|app| {
            tasks::scheduler::spawn(app.handle().clone());
            // 削除済みプロファイルが残した付随データを一度だけ掃除する (#2422)。
            // `.setup` は Tokio ランタイム外なので `tauri::async_runtime::spawn` を使う。
            tauri::async_runtime::spawn(profiles::cleanup::sweep_orphans_once());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::connection::test_connection,
            commands::connection::connect,
            commands::connection::cancel_connect,
            commands::connection::disconnect,
            commands::connection::reconnect,
            commands::connection::ping_session,
            commands::connection::session_tunnel_alive,
            commands::connection::health_probe_all,
            commands::ssh::list_known_hosts,
            commands::ssh::forget_host_key,
            commands::ssh::trust_host_key,
            commands::ssh::resolve_ssh_config_host,
            commands::ssh::list_known_hosts_history,
            commands::ssh::scan_openssh_known_hosts,
            commands::ssh::import_known_hosts,
            commands::query::run_query,
            commands::query::run_maintenance_query,
            commands::query::run_query_transaction,
            commands::bulk_write::bulk_update_cells,
            commands::bulk_write::insert_generated_rows,
            commands::bulk_write::run_chunked_dml_batch,
            commands::query::run_lookup_query,
            commands::query::begin_transaction,
            commands::query::run_in_transaction,
            commands::query::finish_transaction,
            commands::query::transaction_blocked_sessions,
            commands::query::create_savepoint,
            commands::query::rollback_to_savepoint,
            commands::query::release_savepoint,
            commands::query::run_query_stream,
            commands::broadcast::broadcast_compare,
            commands::broadcast::broadcast_sync_sql,
            commands::query::set_emergency_mode,
            commands::query::preview_query_stream,
            commands::query::cancel_stream,
            commands::schema::list_databases,
            commands::schema::list_server_databases,
            commands::schema::list_tables,
            commands::schema::describe_table,
            commands::schema::describe_table_extras,
            commands::schema::list_table_triggers,
            commands::audit_trigger::generate_audit_ddl,
            commands::audit_trigger::get_audit_status,
            commands::schema::list_rls_tables,
            commands::schema::list_publications,
            commands::schema::get_table_replica_identity,
            commands::schema::list_extensions,
            commands::schema::list_extension_dependents,
            commands::schema::list_table_partitions,
            commands::schema::schema_overview,
            commands::schema::foreign_keys,
            commands::schema::list_indexes,
            commands::schema::list_schema_objects,
            commands::schema::get_object_definition,
            commands::schema::get_routine_signature,
            commands::schema::table_row_estimates,
            commands::schema::table_row_estimate,
            commands::schema_tree::load_schema_tree,
            commands::schema_tree::list_tables_all,
            commands::table_open::open_table,
            commands::table_open::open_tables,
            commands::schema::list_table_comments,
            commands::schema::table_statistics,
            commands::schema::describe_database,
            commands::search::search_schema_objects,
            commands::search::find_where_used,
            commands::search::data_search_stream,
            commands::listen::start_pg_listen,
            commands::listen::pg_listen_add_channel,
            commands::listen::pg_listen_remove_channel,
            commands::schema::alter_table_context,
            commands::schema::plan_sqlite_table_rebuild,
            commands::schema::incoming_foreign_keys,
            commands::schema::column_dependencies,
            commands::schema::view_rebuild_plan,
            commands::deadlock::analyze_deadlock,
            commands::server::server_info,
            commands::server::server_metrics,
            commands::server::get_replication_status,
            commands::server::sqlite_maintenance,
            commands::process::list_processes,
            commands::process::get_process_query,
            commands::process::get_process_queries,
            commands::process::kill_processes,
            commands::privileges::list_db_users,
            commands::privileges::list_user_privileges,
            commands::privileges::generate_create_user_sql,
            commands::privileges::generate_drop_user_sql,
            commands::privileges::generate_alter_password_sql,
            commands::privileges::generate_privilege_diff_sql,
            commands::privileges::generate_role_membership_sql,
            commands::privileges::apply_privilege_sql,
            commands::inspector::query_stats_support,
            commands::inspector::sample_live_queries,
            commands::inspector::start_statement_recording,
            commands::inspector::sample_statement_delta,
            commands::profile::profile_column,
            commands::profile::profile_table,
            commands::advisor::analyze_schema_health,
            commands::advisor::check_duplicate_index,
            commands::advisor::ignore_advisor_finding,
            commands::advisor::unignore_advisor_finding,
            commands::diff::compare_schema,
            commands::diff::compare_table_data,
            commands::sync::generate_sync_sql,
            commands::sync::generate_data_sync_sql,
            commands::sync::release_data_diffs,
            commands::sync::apply_sync_sql,
            commands::sync::apply_sqlite_table_rebuild,
            commands::sandbox::create_sandbox,
            commands::sandbox::list_sandboxes,
            commands::sandbox::discard_sandbox,
            commands::sandbox::sandbox_table_diff,
            commands::sandbox::sandbox_schema_diff,
            commands::sandbox::sandbox_advance_base,
            commands::sandbox::sandbox_reset_table,
            commands::profiles::list_profiles,
            commands::profiles::list_skipped_profiles,
            commands::profiles::delete_skipped_profile,
            commands::profiles::reveal_profile_secret,
            commands::profiles::save_profile,
            commands::profiles::delete_profile,
            commands::profiles::reorder_profiles,
            commands::profiles::export_profiles,
            commands::profiles::import_profiles,
            commands::profile_backup::export_profiles_encrypted,
            commands::profile_backup::import_profiles_encrypted,
            commands::snippets::list_snippets,
            commands::snippets::save_snippet,
            commands::snippets::delete_snippet,
            commands::snippets::export_snippets,
            commands::snippets::preview_import_snippets,
            commands::snippets::import_snippets,
            commands::assertions::list_assertions,
            commands::assertions::save_assertion,
            commands::assertions::delete_assertion,
            commands::assertions::preview_assertion_sql,
            commands::assertions::run_assertion,
            commands::assertions::restore_assertion,
            commands::assertions::export_assertions,
            commands::assertions::import_assertions,
            commands::assertions::suggest_accepted_values,
            commands::history::list_history,
            commands::history::get_history_sql,
            commands::history::get_history_sqls,
            commands::history::list_history_sql,
            commands::history::clear_history,
            commands::history::delete_history_entries,
            commands::history::get_history_retention_days,
            commands::history::set_history_retention_days,
            commands::flight_recorder::list_flight_records,
            commands::flight_recorder::clear_flight_records,
            commands::flight_recorder::pin_flight_record,
            commands::flight_recorder::preview_flight_batch,
            commands::flight_recorder::apply_flight_batch,
            commands::flight_recorder::export_flight_plan_sql,
            commands::flight_recorder::export_flight_records,
            commands::flight_recorder::preview_undo,
            commands::flight_recorder::undo_flight_record,
            commands::flight_recorder::preview_redo,
            commands::flight_recorder::redo_flight_record,
            commands::timelapse::timelapse_watch_table,
            commands::timelapse::timelapse_capture,
            commands::timelapse::timelapse_list_watches,
            commands::timelapse::timelapse_diff_generations,
            commands::timelapse::timelapse_row_history,
            commands::timelapse::timelapse_unwatch,
            commands::timelapse::timelapse_clear_all,
            commands::schema_drift::schema_drift_capture,
            commands::schema_drift::schema_drift_list,
            commands::schema_drift::schema_drift_compare,
            commands::schema_drift::schema_drift_set_label,
            commands::schema_drift::schema_drift_revert_sql,
            commands::schema_drift::schema_drift_import_legacy,
            commands::plan_watch::plan_watch_list,
            commands::plan_watch::plan_watch_set,
            commands::plan_watch::plan_watch_refresh,
            commands::plan_watch::plan_watch_import_legacy,
            commands::logs::read_logs,
            commands::logs::clear_logs,
            commands::logs::get_perf_status,
            commands::logs::set_perf_enabled,
            commands::logs::clear_perf_samples,
            commands::logs::build_diagnostic_bundle,
            commands::profiles::check_keyring,
            commands::export::export_query_result,
            commands::export::export_query_stream,
            commands::export::export_tables_xlsx,
            commands::export::mask_export_rows,
            commands::result::result_sort_filter,
            commands::result::result_find,
            commands::result::result_column_stats,
            commands::result::result_duplicate_keys,
            commands::result::release_result,
            commands::result::render_export_text,
            commands::row_merge::preview_row_merge,
            commands::row_merge::apply_row_merge,
            commands::dump::dump_database,
            commands::dump_tools::dump_tool_status,
            commands::dump_tools::install_dump_tool,
            commands::import::parse_csv_preview,
            commands::import::import_csv,
            commands::script::run_sql_script,
            commands::script::analyze_sql_script,
            commands::ai::set_ai_api_key,
            commands::ai::has_ai_api_key,
            commands::ai::run_ai_request,
            commands::ai::test_ai_connection,
            commands::ai::get_ai_usage_history,
            commands::ai::clear_ai_usage_history,
            commands::script::run_sql_batch,
            commands::transfer::transfer_data,
            commands::transfer::preview_transfer,
            commands::subset::preview_subset,
            commands::subset::run_subset,
            commands::clone_rows::preview_clone_rows,
            commands::clone_rows::clone_rows,
            commands::index_whatif::get_index_whatif_support,
            commands::index_whatif::run_index_whatif,
            commands::import::preview_create_table_ddl,
            commands::file::read_text_file,
            commands::file::read_sql_file,
            commands::file::preview_sql_file_encodings,
            commands::cell_blob::fetch_cell_bytes,
            commands::cell_blob::probe_cell_blob,
            commands::cell_blob::save_cell_to_file,
            commands::cell_blob::save_cells_to_folder,
            commands::cell_blob::read_binary_file,
            commands::file::write_binary_file,
            commands::file::write_text_file,
            commands::file::reveal_in_file_manager,
            commands::file::open_project_link,
            commands::window::set_window_title,
            commands::window::set_window_material,
            commands::window::window_material_supported,
            commands::import::get_import_skipped_text,
            commands::import::save_import_skipped_rows,
            commands::import::import_dry_run,
            commands::import::import_xlsx_sheets,
            commands::import_templates::list_import_templates,
            commands::import_templates::save_import_template,
            commands::import_templates::delete_import_template,
            commands::local::create_local_session,
            commands::local::register_local_table,
            commands::local::list_local_tables,
            commands::local::drop_local_table,
            commands::local::save_local_database,
            commands::logical_relations::list_logical_relations,
            commands::logical_relations::save_logical_relations,
            commands::logical_relations::delete_logical_relation,
            commands::logical_relations::export_logical_relations,
            commands::logical_relations::parse_logical_relations_import,
            commands::logical_relations::replace_logical_relations,
            commands::tasks::list_tasks,
            commands::tasks::save_task,
            commands::tasks::delete_task,
            commands::tasks::set_task_enabled,
            commands::tasks::preview_task_schedule,
            commands::tasks::run_task_now,
            commands::tasks::list_task_runs,
            commands::tasks::clear_task_runs,
            commands::tasks::list_assertion_runs,
            commands::tasks::get_scheduler_settings,
            commands::tasks::set_scheduler_settings,
            commands::schema::refresh_schema_cache,
            commands::schema::invalidate_table_cache,
            commands::schema::schema_cache_times,
        ])
        .run(tauri::generate_context!());

    if let Err(e) = result {
        tracing::error!(error = %e, "fatal error while running noobDB");
        // Tauri のイベントループ自体が起動失敗した場合はプロセスを即終了する以外に
        // 回復手段がない。ここでの panic は意図的であり、OS のクラッシュレポートに
        // 原因を残すためにも panic が最適な選択肢となる。
        #[allow(clippy::panic)]
        {
            panic!("error while running noobDB: {e}");
        }
    }
}
