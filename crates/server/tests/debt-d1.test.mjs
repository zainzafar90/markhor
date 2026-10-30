import assert from "node:assert/strict";
import { readdirSync, statSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
import test from "node:test";

const artifacts = fileURLToPath(new URL("../../../target/debug/deps/", import.meta.url));

function binary(crate) {
  const prefix = `${crate}-`;
  const candidates = readdirSync(artifacts)
    .filter((name) => name.startsWith(prefix) && /^[a-f0-9]+$/.test(name.slice(prefix.length)))
    .map((name) => `${artifacts}/${name}`)
    .filter((path) => statSync(path).isFile() && (statSync(path).mode & 0o111) !== 0)
    .sort((a, b) => statSync(b).mtimeMs - statSync(a).mtimeMs);

  assert.ok(candidates.length, `build ${crate} unit tests first`);

  return candidates[0];
}

const cases = [
  ["markhor_server", "queue::ready::tests::a_chat_with_later_queued_sends_keeps_its_first_sends_compare_group"],
  ["markhor_server", "transfer::copy_cancel::tests::a_cancelled_or_missing_transfer_stops_copying_before_the_next_chunk"],
  ["markhor_server", "pull_request::write_stop::tests::a_partial_rerun_names_the_runs_already_started_and_the_unknown_remainder"],
  ["markhor_server", "dispatch::start_stagger::tests::compare_starts_wait_300_ms_while_other_chats_start_immediately"],
  ["markhor_server", "dispatch::folder_locks::timeout_tests::a_save_lock_deadline_returns_git_busy_without_releasing_the_holder"],
  ["markhor_contract", "agent_stdout_lines::tests::an_oversized_line_is_rejected_before_reading_the_whole_stream"],
  ["markhor_server", "transfer::patch_apply::tests::non_utf8_numstat_paths_keep_every_byte"],
  ["markhor_server", "transfer::patch_apply::tests::metadata_errors_other_than_missing_files_refuse_the_patch"],
  ["markhor_server", "mcp::project_setting::tests::a_cancelled_switch_off_still_revokes_before_the_next_writer"],
  ["markhor_server", "models::catalog::tests::no_list_ever_is_unknown_not_empty"],
  ["markhor_server", "schedule::run_now_tests::a_clicks_run_is_still_found_after_the_history_is_pruned"],
  ["markhor_server", "warm::policy::busy_cap_tests::a_cap_never_evicts_running_background_work"],
  ["markhor_server", "pull_request::write_stop::tests::a_connection_failure_never_claims_the_write_did_not_land"],
  ["markhor_server", "pull_request::cache::rate_tests::rate_limits_block_even_a_forced_read_during_cooldown"],
  ["markhor_server", "pull_request::cache::byte_tests::a_large_value_is_served_but_never_kept_past_the_byte_budget"],
  ["markhor_server", "pull_request::deadline::tests::the_whole_read_times_out_even_while_waiting_on_a_cache_slot"],
  ["markhor_server", "peer::body::tests::a_body_that_never_finishes_cannot_outlive_the_call_deadline"],
  ["markhor_server", "conversation::existing::tests::create_replays_its_original_agent_after_a_switch"],
  ["markhor_server", "dispatch::references::tests::a_native_skill_stays_at_the_start_of_the_first_turn"],
  ["markhor_server", "files::git::tests::git_listing_uses_the_pinned_folder_after_its_name_is_replaced"],
  ["markhor_server", "files::walk::tests::a_walk_stays_in_its_pinned_folder_after_a_path_swap"],
  ["markhor_server", "access::rename_boundary_tests::device_rename_parses_and_runs_with_an_explicit_data_directory"],
  ["markhor_server", "access::rename_boundary_tests::rename_and_revoke_share_the_lock_and_never_restore_a_revoked_device"],
];

for (const [crate, name] of cases) {
  test(name, () => {
    const result = spawnSync(binary(crate), [name, "--exact", "--nocapture"], {
      encoding: "utf8",
      timeout: 15_000,
      maxBuffer: 64 * 1024,
    });

    assert.ifError(result.error);
    assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
    assert.match(result.stdout, /1 passed; 0 failed/);
  });
}
