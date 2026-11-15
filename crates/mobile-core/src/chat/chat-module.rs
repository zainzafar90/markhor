#[path = "chat-blocks.rs"]
pub mod chat_blocks;
#[path = "chat-cache-notice.rs"]
pub mod chat_cache_notice;
#[path = "chat-command-label.rs"]
pub mod chat_command_label;
#[path = "chat-command-label-prefix.rs"]
pub mod chat_command_label_prefix;
#[path = "chat-command-label-unwrap.rs"]
pub mod chat_command_label_unwrap;
#[path = "chat-command-label-words.rs"]
pub mod chat_command_label_words;
#[path = "chat-compacting.rs"]
pub mod chat_compacting;
#[path = "chat-composer.rs"]
pub mod chat_composer;
#[path = "chat-ctx.rs"]
pub mod chat_ctx;
#[path = "chat-delivery.rs"]
pub mod chat_delivery;
#[cfg(test)]
#[path = "chat-delivery-held-files-tests.rs"]
mod chat_delivery_held_files_tests;
#[cfg(test)]
#[path = "chat-delivery-kit.rs"]
pub(crate) mod chat_delivery_kit;
#[cfg(test)]
#[path = "chat-delivery-lanes-tests.rs"]
mod chat_delivery_lanes_tests;
#[path = "chat-delivery-names.rs"]
mod chat_delivery_names;
#[cfg(test)]
#[path = "chat-delivery-names-tests.rs"]
mod chat_delivery_names_tests;
#[cfg(test)]
#[path = "chat-delivery-pages-kit.rs"]
pub(crate) mod chat_delivery_pages_kit;
#[cfg(test)]
#[path = "chat-delivery-probe.rs"]
pub(crate) mod chat_delivery_probe;
#[cfg(test)]
#[path = "chat-delivery-rejected-tests.rs"]
mod chat_delivery_rejected_tests;
#[cfg(test)]
#[path = "chat-delivery-retry-tests.rs"]
mod chat_delivery_retry_tests;
#[path = "chat-delivery-settle.rs"]
mod chat_delivery_settle;
#[cfg(test)]
#[path = "chat-delivery-tests.rs"]
mod chat_delivery_tests;
#[path = "chat-demo.rs"]
pub mod chat_demo;
#[path = "chat-demo-cards.rs"]
pub mod chat_demo_cards;
#[path = "chat-demo-created.rs"]
pub mod chat_demo_created;
#[path = "chat-demo-gallery.rs"]
pub mod chat_demo_gallery;
#[path = "chat-demo-lab.rs"]
pub mod chat_demo_lab;
#[path = "chat-demo-misc.rs"]
pub mod chat_demo_misc;
#[path = "chat-demo-ops.rs"]
pub mod chat_demo_ops;
#[path = "chat-demo-pictures.rs"]
pub mod chat_demo_pictures;
#[path = "chat-demo-resolve.rs"]
pub mod chat_demo_resolve;
#[cfg(test)]
#[path = "chat-demo-review-tests.rs"]
mod chat_demo_review_tests;
#[path = "chat-demo-rich.rs"]
pub mod chat_demo_rich;
#[cfg(test)]
#[path = "chat-demo-run-tests.rs"]
mod chat_demo_run_tests;
#[path = "chat-demo-settings.rs"]
pub mod chat_demo_settings;
#[path = "chat-demo-show.rs"]
pub mod chat_demo_show;
#[cfg(test)]
#[path = "chat-demo-show-tests.rs"]
mod chat_demo_show_tests;
#[path = "chat-demo-steps.rs"]
pub mod chat_demo_steps;
#[path = "chat-demo-stream.rs"]
pub mod chat_demo_stream;
#[cfg(test)]
#[path = "chat-demo-tests.rs"]
mod chat_demo_tests;
#[cfg(test)]
#[path = "chat-discard-tests.rs"]
mod chat_discard_tests;
#[cfg(test)]
#[path = "chat-fence-tests.rs"]
mod chat_fence_tests;
#[path = "chat-fold.rs"]
pub mod chat_fold;
#[path = "chat-fold-ask.rs"]
pub mod chat_fold_ask;
#[path = "chat-fold-misc.rs"]
pub mod chat_fold_misc;
#[path = "chat-fold-resolve.rs"]
pub mod chat_fold_resolve;
#[path = "chat-fold-run.rs"]
pub mod chat_fold_run;
#[path = "chat-handle.rs"]
pub mod chat_handle;
#[path = "chat-handle-files.rs"]
pub mod chat_handle_files;
#[path = "chat-handle-image.rs"]
pub mod chat_handle_image;
#[path = "chat-handle-options.rs"]
pub mod chat_handle_options;
#[path = "chat-handle-reply.rs"]
pub mod chat_handle_reply;
#[path = "chat-handle-send.rs"]
pub mod chat_handle_send;
#[path = "chat-handle-settings.rs"]
pub mod chat_handle_settings;
#[path = "chat-handle-suggest.rs"]
pub mod chat_handle_suggest;
#[cfg(test)]
#[path = "chat-heap-tests.rs"]
pub(crate) mod chat_heap_tests;
#[path = "chat-idle-notice.rs"]
pub mod chat_idle_notice;
#[path = "chat-live.rs"]
pub mod chat_live;
#[path = "chat-live-apply.rs"]
pub mod chat_live_apply;
#[path = "chat-live-cache.rs"]
pub mod chat_live_cache;
#[cfg(test)]
#[path = "chat-live-commit-tests.rs"]
mod chat_live_commit_tests;
#[path = "chat-live-discard.rs"]
pub mod chat_live_discard;
#[path = "chat-live-discard-create.rs"]
pub mod chat_live_discard_create;
#[path = "chat-live-download.rs"]
pub mod chat_live_download;
#[path = "chat-live-files.rs"]
pub mod chat_live_files;
#[path = "chat-live-held-files.rs"]
pub mod chat_live_held_files;
#[path = "chat-live-image.rs"]
pub mod chat_live_image;
#[cfg(test)]
#[path = "chat-live-image-tests.rs"]
mod chat_live_image_tests;
#[path = "chat-live-load.rs"]
pub mod chat_live_load;
#[path = "chat-live-open.rs"]
pub mod chat_live_open;
#[path = "chat-live-options.rs"]
pub mod chat_live_options;
#[cfg(test)]
#[path = "chat-live-overflow-tests.rs"]
mod chat_live_overflow_tests;
#[path = "chat-live-part.rs"]
pub mod chat_live_part;
#[cfg(test)]
#[path = "chat-live-part-tests.rs"]
mod chat_live_part_tests;
#[path = "chat-live-prompt.rs"]
pub mod chat_live_prompt;
#[path = "chat-live-reply.rs"]
pub mod chat_live_reply;
#[path = "chat-live-resolve.rs"]
pub mod chat_live_resolve;
#[path = "chat-live-resolve-local.rs"]
pub mod chat_live_resolve_local;
#[path = "chat-live-resolve-real.rs"]
pub mod chat_live_resolve_real;
#[path = "chat-live-resume.rs"]
pub mod chat_live_resume;
#[path = "chat-live-send.rs"]
pub mod chat_live_send;
#[path = "chat-live-settings.rs"]
pub mod chat_live_settings;
#[path = "chat-live-source.rs"]
pub mod chat_live_source;
#[path = "chat-live-splice.rs"]
pub mod chat_live_splice;
#[path = "chat-live-stop.rs"]
pub mod chat_live_stop;
#[path = "chat-live-suggest.rs"]
pub mod chat_live_suggest;
#[path = "chat-live-switch.rs"]
pub mod chat_live_switch;
#[path = "chat-live-tool.rs"]
pub mod chat_live_tool;
#[cfg(test)]
#[path = "chat-load-retry-tests.rs"]
mod chat_load_retry_tests;
#[path = "chat-mention-chips.rs"]
pub mod chat_mention_chips;
#[path = "chat-model-name.rs"]
pub mod chat_model_name;
#[path = "chat-notifier.rs"]
pub mod chat_notifier;
#[path = "chat-notifier-lane.rs"]
pub mod chat_notifier_lane;
#[path = "chat-open.rs"]
pub mod chat_open;
#[path = "chat-options-rules.rs"]
pub mod chat_options_rules;
#[cfg(test)]
#[path = "chat-outbox-tests.rs"]
mod chat_outbox_tests;
#[cfg(test)]
#[path = "chat-pairing-tests.rs"]
mod chat_pairing_tests;
#[path = "chat-project.rs"]
pub mod chat_project;
#[path = "chat-project-bits.rs"]
pub mod chat_project_bits;
#[path = "chat-project-parked.rs"]
pub mod chat_project_parked;
#[path = "chat-project-rows.rs"]
pub mod chat_project_rows;
#[path = "chat-project-steps.rs"]
pub mod chat_project_steps;
#[cfg(test)]
#[path = "chat-prompt-composer-tests.rs"]
mod chat_prompt_composer_tests;
#[cfg(test)]
#[path = "chat-prompt-lookup-tests.rs"]
mod chat_prompt_lookup_tests;
#[cfg(test)]
#[path = "chat-prompt-tests.rs"]
mod chat_prompt_tests;
#[cfg(test)]
#[path = "chat-recovery-action-tests.rs"]
mod chat_recovery_action_tests;
#[cfg(test)]
#[path = "chat-recovery-edge-tests.rs"]
mod chat_recovery_edge_tests;
#[path = "chat-rows.rs"]
pub mod chat_rows;
#[path = "chat-rows-log.rs"]
pub mod chat_rows_log;
#[path = "chat-rows-splice.rs"]
pub mod chat_rows_splice;
#[cfg(test)]
#[path = "chat-run-agree-tests.rs"]
mod chat_run_agree_tests;
#[path = "chat-run-check.rs"]
pub mod chat_run_check;
#[cfg(test)]
#[path = "chat-saved-aside-tests.rs"]
mod chat_saved_aside_tests;
#[cfg(test)]
#[path = "chat-send-again-tests.rs"]
mod chat_send_again_tests;
#[path = "chat-sinks.rs"]
pub mod chat_sinks;
#[path = "chat-state.rs"]
pub mod chat_state;
#[path = "chat-steer.rs"]
pub mod chat_steer;
#[cfg(test)]
#[path = "chat-stop-tests.rs"]
mod chat_stop_tests;
#[path = "chat-suggest-apply.rs"]
pub mod chat_suggest_apply;
#[path = "chat-suggest-cache.rs"]
pub mod chat_suggest_cache;
#[path = "chat-suggest-code.rs"]
pub mod chat_suggest_code;
#[path = "chat-suggest-mention.rs"]
pub mod chat_suggest_mention;
#[path = "chat-suggest-slash.rs"]
pub mod chat_suggest_slash;
#[path = "chat-suggest-trigger.rs"]
pub mod chat_suggest_trigger;
#[path = "chat-tool-line.rs"]
pub mod chat_tool_line;
#[cfg(test)]
#[path = "chat-tool-secret-tests.rs"]
mod chat_tool_secret_tests;
#[path = "chat-tools.rs"]
pub mod chat_tools;
#[path = "chat-upload-phase.rs"]
pub mod chat_upload_phase;
#[path = "chat-upload-track.rs"]
pub mod chat_upload_track;
#[path = "chat-wait.rs"]
pub mod chat_wait;
#[path = "chat-wipe.rs"]
pub mod chat_wipe;
#[cfg(test)]
#[path = "chat-wipe-tests.rs"]
mod chat_wipe_tests;
