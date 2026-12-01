# Zaplex Desktop — English (source-of-truth locale)
# 本文件由多 agent 并行编辑,各自维护自己的 SECTION,key 以 surface 前缀隔离避免冲突。
# 加 key 时 ctrl-F 找到对应 SECTION 头追加;新 surface 在文件末尾加新 SECTION。
#
# 命名规范:kebab-case,前缀按 surface,例 settings-ai-title / drive-folder-rename-title
# 变量插值用 Fluent { $name } 语法,不要拼接

# =============================================================================
# SECTION: common (Owner: foundation)
# =============================================================================

app-name = Zaplex
app-tagline = The local-first agentic terminal for developers

common-ok = OK
common-cancel = Cancel
common-apply = Apply
common-save = Save
common-delete = Delete
common-confirm = Confirm
common-close = Close
common-reset = Reset
common-back = Back
common-next = Next
common-yes = Yes
common-no = No
common-continue = Continue
common-approve = Approve
common-deny = Deny
common-import = Import
common-upgrade = Upgrade
common-default = Default
common-editing = Editing
common-viewing = Viewing
common-tooltip-enter-edit-mode = Click to start editing
common-tooltip-exit-edit-mode = Click to exit editing
common-restored = Restored
common-continued = Continued
common-deleted = Deleted
common-send-feedback = Send Feedback
common-something-went-wrong = Something went wrong
common-no-results-found = No results found.
common-edit = Edit
common-add = Add
common-remove = Remove
common-rename = Rename
common-copy = Copy
common-paste = Paste
common-search = Search
common-view = View
common-loading = Loading…
common-error = Error
common-warning = Warning
common-info = Info
common-success = Success
common-all = All
common-none = None
common-unknown = Unknown
common-open = Open
common-restore = Restore
common-duplicate = Duplicate
common-export = Export
common-trash = Trash
common-copy-link = Copy link
common-untitled = Untitled
common-retry = Retry
common-maximize = Maximize
common-discard = Discard
common-undo = Undo
common-commit = Commit
common-push = Push
common-publish = Publish
common-create = Create
common-configure = Configure
common-dismiss = Dismiss
common-manage = Manage
common-failed = Failed
common-done = Done
common-working = Working
common-cut = Cut
common-previous = Previous
common-suggested = Suggested
common-copied-to-clipboard = Copied to clipboard
common-new = New
common-no-results = No results
common-learn-more = Learn more
common-skip = Skip
common-get-warping = Get Zapping
common-try-again = Try again
common-settings = Settings
common-recommended = Recommended
common-enabled = Enabled
common-disabled = Disabled
common-free = Free
common-list-prefix = {" - "}
common-current-directory = the current directory

# =============================================================================
# SECTION: agent-management (Owner: agent-i18n-remaining)
# Files: app/src/ai/agent_management/**
# =============================================================================

agent-management-filter-all-tooltip = View your agent tasks plus all shared team tasks
agent-management-filter-personal = Personal
agent-management-filter-personal-tooltip = View agent tasks you created
agent-management-get-started = Get started
agent-management-view-agents = View Agents
agent-management-clear-filters = Clear filters
agent-management-clear-all = Clear all
agent-management-new-agent = New agent
agent-management-status = Status
agent-management-source = Source
agent-management-created-on = Created on
agent-management-has-artifact = Has artifact
agent-management-harness = Harness
agent-management-environment = Environment
agent-management-created-by = Created by
agent-management-last-24-hours = Last 24 hours
agent-management-past-3-days = Past 3 days
agent-management-last-week = Last week
agent-management-artifact-pull-request = Pull Request
agent-management-artifact-plan = Plan
agent-management-artifact-screenshot = Screenshot
agent-management-artifact-file = File
agent-management-source-scheduled = Scheduled
agent-management-source-local-agent = Zaplex (local agent)
agent-management-source-cloud-agent = Zaplex agent
agent-management-source-oz-web = Agent
agent-management-source-github-action = GitHub Action
agent-management-no-session-available = No session available
agent-management-session-expired = Session expired
agent-management-session-expired-tooltip = Sessions expire after one week and cannot be opened.
agent-management-metadata-source = Source: { $source }
agent-management-metadata-harness = Harness: { $harness }
agent-management-metadata-run-time = Run time: { $run_time }
agent-management-metadata-credits-used = Credits used: { $usage }
agent-management-environment-selected = Environment: { $environment }
agent-management-loading-cloud-runs = Loading agent runs

# =============================================================================
# SECTION: workspace-runtime (Owner: agent-i18n-remaining)
# Files: app/src/workspace/view.rs
# =============================================================================

workspace-menu-update-warp-manually = Update Zaplex manually
workspace-menu-whats-new = What's new
workspace-menu-settings = Settings
workspace-menu-keyboard-shortcuts = Keyboard shortcuts
workspace-menu-documentation = Documentation
workspace-menu-feedback = Feedback
workspace-menu-view-warp-logs = View Zaplex logs
workspace-menu-slack = Slack
workspace-toast-failed-load-conversation = Failed to load conversation.
workspace-toast-failed-load-conversation-for-forking = Failed to load conversation for forking.
workspace-toast-conversation-forking-failed = Conversation forking failed.
workspace-toast-no-terminal-pane-for-context = No terminal pane open. Open a new pane to attach as context.
workspace-toast-plan-already-in-context = This plan is already in context.
workspace-toast-command-still-running = A command in this session is still running.
workspace-toast-cannot-open-terminal-session = Cannot open a new terminal session
workspace-toast-out-of-ai-credits = Looks like you're out of AI credits.
workspace-toast-upgrade-more-credits = Upgrade for more credits.
workspace-toast-disabled-synchronized-inputs = Disabled all synchronized inputs.
workspace-toast-conversation-deleted = Conversation deleted
workspace-search-repos-placeholder = Search repos
workspace-search-tabs-placeholder = Search tabs...
terminal-onekey-search-placeholder = Search saved SSH credentials...
terminal-onekey-search-no-results = No matching SSH credentials
workspace-rearrange-toolbar-items = Re-arrange toolbar items
workspace-new-session-agent = Agent
workspace-new-session-terminal = Terminal
workspace-new-session-cloud-oz = Agent tab
workspace-new-session-local-docker-sandbox = Local Docker Sandbox
workspace-new-worktree-config = New worktree config
workspace-new-tab-config = New tab config
workspace-reopen-closed-session = Reopen closed session
app-menu-new-window = New Window
app-menu-save-new = Save New...
app-menu-launch-configurations = Launch Configurations
app-menu-warp = Zaplex
app-menu-preferences = Preferences
app-menu-privacy-policy = Privacy Policy...
app-menu-debug = Debug
app-menu-set-default-terminal = Set Zaplex as Default Terminal
app-menu-file = File
app-menu-edit = Edit
app-menu-use-warp-prompt = Use Zaplex's Prompt
app-menu-copy-on-select-terminal = Copy on Select within the Terminal
app-menu-synchronize-inputs = Synchronize Inputs
app-menu-view = View
app-menu-toggle-mouse-reporting = Toggle Mouse Reporting
app-menu-toggle-scroll-reporting = Toggle Scroll Reporting
app-menu-toggle-focus-reporting = Toggle Focus Reporting
app-menu-compact-mode = Compact Mode
app-menu-tab = Tab
app-menu-ai = AI
app-menu-blocks = Blocks
app-menu-drive = Drive
app-menu-show-in-band-command-blocks = Show In-band Command Blocks
app-menu-hide-in-band-command-blocks = Hide In-band Command Blocks
app-menu-show-zaplexified-ssh-blocks = Show SSH Blocks with Shell Integration
app-menu-hide-zaplexified-ssh-blocks = Hide SSH Blocks with Shell Integration
app-menu-show-initialization-block = Show Initialization Block
app-menu-hide-initialization-block = Hide Initialization Block
app-menu-window = Window
app-menu-enable-shell-debug-mode = Enable Shell Debug Mode (-x) for New Sessions
app-menu-disable-shell-debug-mode = Disable Shell Debug Mode (-x) for New Sessions
app-menu-enable-pty-recording = Enable PTY Recording Mode (warp.pty.recording)
app-menu-disable-pty-recording = Disable PTY Recording Mode (warp.pty.recording)
app-menu-enable-in-band-generators = Enable in-band generators for new sessions
app-menu-disable-in-band-generators = Disable in-band generators for new sessions
app-menu-manually-toggle-network-status = Manually Toggle Network Status
app-menu-export-default-settings-csv = Export Default Settings as CSV to home dir
app-menu-create-anonymous-user = Create anonymous user
app-menu-send-feedback = Send Feedback...
app-menu-help = Help
app-menu-warp-documentation = Zaplex Documentation...
app-menu-github-issues = GitHub Issues...
app-menu-warp-slack-community = Zaplex Slack Community...
workspace-update-and-relaunch-warp = Update and relaunch Zaplex
workspace-updating-to-version = Updating to ({ $version })
workspace-update-warp-manually = Update Zaplex manually
pane-get-started-title = Get started
pane-new-tab-title = New tab

# =============================================================================
# SECTION: terminal-runtime (Owner: agent-i18n-remaining)
# Files: app/src/terminal/view.rs
# =============================================================================

terminal-banner-completions-not-working-prefix = Seems like your completions are not working (
terminal-banner-more-info-lower = more info
terminal-banner-more-info = More info
terminal-banner-completions-not-working-middle = ). Enabling shell integration via tmux in {" "}
terminal-banner-settings = settings
terminal-banner-completions-not-working-suffix =  may resolve this issue.
terminal-banner-shell-config-incompatible = Your shell configuration is incompatible with Zaplex...{"  "}
terminal-banner-did-you-intend = Did you intend {" "}
terminal-banner-move-cursor =  to move the cursor?
terminal-toast-powershell-subshells-not-supported = PowerShell subshells not supported
terminal-dont-ask-again = Don't ask me this again
terminal-clear-upload = Clear upload
terminal-manage-defaults = Manage defaults
terminal-free-credits = Free credits
terminal-cloud-agent-run = Agent run
terminal-agent-header-for-terminal = for terminal
ssh-remote-choice-title = SSH extension for this connection
ssh-remote-choice-install-extension = Install Zaplex's SSH extension
ssh-remote-choice-install-extension-desc = Enables file browsing, code review, and command completion on this host.
ssh-remote-choice-continue-without-installing = Continue without installing
ssh-remote-choice-continue-without-installing-desc = Opens the shell without the extension.
ssh-remote-choice-manage-zaplexify-settings = Manage shell & SSH settings
ai-document-show-version-history = Show version history
ai-document-update-agent = Update Agent
ai-document-save-and-sync-tooltip = Save and auto-sync this plan to your Zaplex Drive
ai-document-show-in-warp-drive = Show in Zaplex Drive
ai-document-save-as-markdown-file = Save as markdown file
ai-document-attach-to-active-session = Attach to active session
ai-document-copy-plan-id = Copy plan ID
ai-document-plan-id-copied = Plan ID copied to clipboard
ai-conversation-view-in-oz = View run
ai-conversation-view-in-oz-tooltip = View this agent run
ai-block-open-in-github = Open in GitHub
ai-block-open-in-code-review = Open in code review
ai-block-manage-rules = Manage rules
ai-block-review-changes = Review changes
ai-block-open-all-in-code-review = Open all in code review
ai-block-dont-show-again = Don't show again
ai-block-rewind = Rewind
ai-block-rewind-tooltip = Rewind to before this block
ai-block-remove-queued-prompt = Remove queued prompt
ai-block-send-now = Send now
ai-block-check-now =  · Check now
ai-block-check-now-tooltip = Ask the agent to check this command now, skipping its timer.
ai-block-resume-conversation = Resume conversation
ai-block-continue-conversation = Continue conversation
ai-block-fork-conversation = Fork conversation
ai-block-show-credit-usage-details = Show credit usage details
ai-block-follow-up-existing-conversation = Follow up with existing conversation
ai-block-accept = Accept
ai-block-auto-approve = Auto-approve
ai-rule-add-rule = Add rule
ai-rule-edit-rule = Edit rule
ai-rule-delete-rule = Delete rule
ai-footer-enable-live-status = Enable live status
ai-footer-enable-live-status-tooltip = Install the Warp plugin so Zaplex reliably detects when this agent is working, waiting or done
ai-footer-notifications-setup-instructions = Notifications setup instructions
ai-footer-install-plugin-instructions-tooltip = View instructions to install the Warp plugin
ai-footer-update-warp-plugin = Update Warp plugin
ai-footer-plugin-update-available-tooltip = A new version of the Warp plugin is available
ai-footer-plugin-update-instructions = Plugin update instructions
ai-footer-plugin-update-instructions-tooltip = View instructions to update the Warp plugin
ai-footer-context-window-usage-tooltip = Context window usage
ai-footer-choose-environment-tooltip = Choose an environment
ai-footer-file-explorer = File explorer
ai-footer-open-file-explorer = Open file explorer
ai-footer-rich-input = Rich Input
ai-footer-open-rich-input = Open Rich Input
ai-footer-open-coding-agent-settings = Open coding agent settings
ai-footer-subscription-agent-settings = Agent settings
ai-footer-subscription-allow = Allow
ai-footer-subscription-allow-for-session = Allow for session
ai-footer-subscription-resume = Resume
ai-footer-subscription-restart = Restart
ai-footer-subscription-end = End
ai-footer-subscription-new-conversation = New conversation
ai-footer-subscription-back-to-shell = Back to shell
ai-footer-subscription-change-agent = Change agent
ai-footer-subscription-change-account = Change account
ai-footer-subscription-change-model = Change model
ai-footer-subscription-choose-agent = Choose agent
ai-footer-subscription-choose-account = Choose account
ai-footer-subscription-choose-model = Choose model
ai-footer-subscription-switch-location = Switch to { $host } · Directory { $directory }
ai-footer-subscription-local-machine = Local machine
ai-footer-subscription-default-account = Default subscription
ai-footer-subscription-remote-default-account = Remote default subscription
ai-footer-subscription-choose-directory = Choose directory…
ai-footer-subscription-enter-remote-directory = Enter an absolute remote directory or .…
ai-footer-subscription-use-directory = Use directory { $directory }
ai-footer-subscription-use-host-default-directory = Use host default directory
ai-footer-subscription-location = Host { $host } · Directory { $directory }
ai-footer-subscription-selection-required = Selection required
ai-footer-subscription-selection-required-detail = Choose an agent, account, or model before sending a prompt.
ai-footer-subscription-selection-required-disabled = Choose an agent, account, or model before sending a prompt.
ai-footer-subscription-status-no-agent = No supported agent installed
ai-footer-subscription-detail-no-agent = Install Claude Code or Codex, then return to this conversation.
ai-footer-subscription-status-not-signed-in = { $agent } is not signed in
ai-footer-subscription-detail-not-signed-in = Sign in with { $agent } before sending this prompt.
ai-footer-subscription-status-ready = Ready
ai-footer-subscription-detail-ready = The selected agent is ready for your next prompt.
ai-footer-subscription-status-starting = Starting
ai-footer-subscription-detail-starting = The selected agent session is starting.
ai-footer-subscription-status-responding = Responding
ai-footer-subscription-detail-responding = The selected agent is responding.
ai-footer-subscription-status-running-tool = Running { $tool }
ai-footer-subscription-detail-running-tool = The selected agent is running { $tool }.
ai-footer-subscription-status-waiting-for-approval = Waiting for approval
ai-footer-subscription-detail-waiting-for-approval = Review the requested action before the agent can continue.
ai-footer-subscription-approval-required = Approval required for { $kind }: { $description }
ai-footer-subscription-status-turn-complete = Turn complete
ai-footer-subscription-detail-turn-complete = Continue the recorded session or start over.
ai-footer-subscription-status-session-ended = Session ended
ai-footer-subscription-detail-session-ended = This session cannot accept more prompts.
ai-footer-subscription-identity-id = ID { $id }
ai-footer-subscription-identity-named-id = { $name } · ID { $id }
ai-footer-subscription-model-resolved = resolved { $model }
ai-footer-subscription-session-target = { $agent } · { $account } · { $host } · { $directory } · { $model }
ai-footer-subscription-field-agent = Agent
ai-footer-subscription-field-account = Account
ai-footer-subscription-field-host = Host
ai-footer-subscription-field-directory = Directory
ai-footer-subscription-field-model = Model
ai-footer-subscription-field-session = Session
ai-footer-subscription-field-status = Status
ai-footer-subscription-status-incompatible-cli = Incompatible agent CLI
ai-footer-subscription-status-remote-unavailable = Remote host unavailable
ai-footer-subscription-status-model-discovery-failed = Model discovery failed
ai-footer-subscription-status-needs-attention = Agent needs attention
ai-footer-subscription-disabled-no-agent = Install a supported agent before sending a prompt.
ai-footer-subscription-disabled-not-signed-in = Sign in with { $agent } before sending a prompt.
ai-footer-subscription-disabled-starting = Wait for the agent session to start.
ai-footer-subscription-disabled-responding = Wait for the current response to finish.
ai-footer-subscription-disabled-running-tool = Wait for { $tool } to finish.
ai-footer-subscription-disabled-waiting-for-approval = Resolve the approval request before sending another prompt.
ai-footer-subscription-disabled-session-ended = Start a new conversation or return to the shell.
ai-footer-subscription-disabled-recoverable-error = Recover or restart the agent session before sending another prompt.
ai-footer-subscription-recoverable-error-fallback = The agent reported a recoverable error.
ai-footer-subscription-session-claude = Claude { $id }
ai-footer-subscription-session-codex = Codex { $id }
ai-ask-user-question-placeholder = Type your answer and press Enter
ai-ask-user-questions-skipped = Questions skipped
ai-ask-user-answered-question = Answered question
ai-ask-user-answered-all-questions = Answered all { $total } questions
ai-ask-user-answered-count = Answered { $answered_count } of { $total } questions
ai-code-diff-requested-edit-title = Requested Edit
ai-cloud-setup-visit-oz = Open agent setup
ai-inline-code-diff-review-changes = Review changes
ai-execution-profile-name-placeholder = e.g. "YOLO code"
ai-execution-profile-delete-profile = Delete profile
ai-assistant-copy-transcript-tooltip = Copy transcript to clipboard
code-comment = Comment
code-copy-file-path = Copy file path
code-select-all = Select all
code-replace-all = Replace all
code-goto-line-placeholder = Line number:Column
code-open-file-unavailable-remote-tooltip = Opening files is unavailable for remote sessions
code-view-markdown-preview = View Markdown preview
markdown-display-mode-rendered = Rendered
markdown-display-mode-raw = Raw
code-review-commit-and-create-pr = Commit and create PR
notebook-link-text-placeholder = Text
notebook-link-url-placeholder = Link (web or file)
notebook-block-embed = Embed
notebook-block-divider = Divider
notebook-insert-block-tooltip = Insert block
notebook-refresh-notebook = Refresh notebook
notebook-refresh-file = Refresh file
notebook-open-in-editor = Open in editor
notebook-sign-in-to-edit = Sign in to edit
editor-custom-keybinding = Custom...
editor-change-keybinding = Change keybinding
autosuggestion-ignore-this-suggestion = Ignore this suggestion
codex-use-latest-model = Use latest codex model
zap-launch-visit-repo = Visit the repo
zap-launch-title = Zaplex is now open-source
zap-launch-description = You, our community, can participate in building Zaplex using an agent-first workflow.
zap-launch-contribute-title = Contribute
zap-launch-contribute-description = Zaplex's client code is now open source. Get started by using the /feedback skill to open an issue, and follow the contribution guidelines here.
zap-launch-contribute-link-text = here
zap-launch-oad-title = Open Automated Development
zap-launch-oad-description = The Zaplex repo is managed by an agent-first local workflow.
zap-launch-auto-model-title = Introducing 'auto (open-weights)'
zap-launch-auto-model-description = We've added a new auto model that picks the best open weight model for a task, like Kimi or MiniMax.
hoa-see-whats-new = See what's new
hoa-finish = Finish
session-config-get-warping = Get Zapping
# Tab-config / new-worktree modals (WS2: strings that used to be hard literals)
session-config-modal-title = Create your first tab config
session-config-modal-subtitle-with-type = Set up a reusable starting point for your tabs. Pick a repo, choose a session type, and optionally attach a worktree. Use it whenever you want to open a new tab with this setup.
session-config-modal-subtitle-no-type = Set up a reusable starting point for your tabs. Pick a repo, optionally attach a worktree, and use it whenever you want to open a new tab with this setup.
new-worktree-title = New worktree
new-worktree-select-repo = Select repository
new-worktree-select-branch = Select branch
new-worktree-autogenerate = Autogenerate worktree branch name
new-worktree-name-label = Worktree branch name
new-worktree-name-placeholder = my-feature-branch
new-worktree-invalid-name = Name can only contain letters, numbers, hyphens, and underscores
cockpit-spawn-card-remote-dir-placeholder = remote directory (absolute path) — blank = host home
# Native modal + AI settings page (WS2)
native-modal-dont-show-again = Don't show again.
settings-ai-agent-tips-show = Show agent tips
settings-ai-agent-tips-hide = Hide agent tips
settings-ai-use-agent-footer-show = Show "Use Agent" footer
settings-ai-use-agent-footer-hide = Hide "Use Agent" footer
settings-ai-resets-at = Resets { $time }
settings-ai-context-window-label = Context window (tokens)
# Git dialog (commit / push / publish / PR) — WS2
git-dialog-error-nothing-to-commit = No changes to commit.
git-dialog-error-identity = Git identity not configured. Set user.name and user.email.
git-dialog-error-non-fast-forward = Remote has new changes — pull before pushing.
git-dialog-error-no-remote = No remote configured for this branch.
git-dialog-error-auth = Authentication failed. Check your Git credentials.
git-dialog-error-network = Network error. Check your connection.
git-dialog-error-repo-not-found = Remote repository not found.
git-dialog-error-gh-missing = GitHub CLI (gh) not installed. See https://cli.github.com/.
git-dialog-error-gh-unauth = GitHub CLI not authenticated. Run `gh auth login`.
git-dialog-error-generic = Git operation failed.
git-dialog-title-commit = Commit your changes
git-dialog-title-publish = Publish branch
git-dialog-title-push = Push changes
git-dialog-title-create-pr = Create pull request
git-dialog-loading-commit = Committing…
git-dialog-loading-publish = Publishing…
git-dialog-loading-push = Pushing…
git-dialog-loading-create-pr = Creating…
git-dialog-commit-need-message = Enter a commit message
git-dialog-branch-label = Branch
git-dialog-changes-label = Changes
git-dialog-file-count = { $count ->
        [one] { $count } file
       *[other] { $count } files
    }
git-dialog-committing = Committing…
git-dialog-commit-and-push = Commit and push
git-dialog-commit-and-publish = Commit and publish
git-dialog-enter-commit-message = Enter a commit message
git-dialog-toast-committed = Changes successfully committed.
git-dialog-toast-committed-pushed = Changes committed and pushed.
git-dialog-include-unstaged = Include unstaged
git-dialog-creating = Creating…
git-dialog-default-branch = default branch
git-dialog-publishing = Publishing…
git-dialog-pushing = Pushing…
git-dialog-toast-published = Branch successfully published.
git-dialog-toast-pushed = Changes successfully pushed.
git-dialog-included-commits = Included commits
uri-custom-uri-invalid = Custom URI is invalid.
context-node-install-nvm = Install nvm
context-node-install-node = nvm install node
context-node-installed = Installed
context-chip-change-git-branch = Change git branch
context-chip-view-pull-request = View pull request
context-chip-change-working-directory = Change working directory
context-chip-working-directory = Working directory
settings-ai-repo-placeholder = e.g. ~/code-repos/repo
settings-ai-commands-comma-separated-placeholder = Commands, comma separated
settings-ai-regex-example-placeholder = e.g. ls .*
settings-ai-command-supports-regex-placeholder = command (supports regex)
settings-ai-default-placeholder = default
settings-working-directory-path-placeholder = Directory path
settings-startup-shell-executable-path-placeholder = Executable path
drive-sharing-only-people-invited = Only people invited
drive-sharing-anyone-with-link = Anyone with the link
drive-sharing-only-invited-teammates = Local access only
drive-sharing-teammates-with-link = Local access with link
terminal-zaplexify-subshell = Enable shell integration
terminal-zaplexify-subshell-tooltip = Enable Zaplex shell integration in this session
terminal-use-agent = Use agent
terminal-use-agent-tooltip = Ask the Zaplex agent to assist
terminal-use-agent-dismiss = Dismiss
terminal-use-agent-dont-show-again = Don't show again
terminal-give-control-back-to-agent = Give control back to agent
terminal-resume-agent-tooltip = Ask the Zaplex agent to resume
terminal-voice-input-tooltip = Voice input
terminal-attach-file-tooltip = Attach file
terminal-slash-commands-tooltip = Slash commands
terminal-profiles = Profiles
terminal-manage-profiles = Manage profiles
terminal-continue-locally = Continue locally
terminal-fork-conversation-locally-tooltip = Fork this conversation locally
terminal-open-in-warp = Open in Zaplex
terminal-open-conversation-in-warp-tooltip = Open this conversation in the Zaplex desktop app
terminal-stop-sharing = Stop sharing
terminal-copy-session-sharing-link = Copy session sharing link
terminal-shared-session-make-editor = Make editor
terminal-shared-session-make-viewer = Make viewer
terminal-shared-session-change-role = Change role
terminal-choose-execution-profile-tooltip = Choose an AI execution profile
terminal-choose-agent-model-tooltip = Choose an agent model
terminal-input-cli-agent-rich-input-hint = Tell the agent what to build...
terminal-input-enter-prompt-for-agent = Enter prompt for { $agent }...
terminal-input-cloud-agent-hint = Kick off an agent
terminal-input-a11y-label = Command Input.
terminal-input-a11y-helper = Input your shell command, press enter to execute. Press cmd-up to navigate to output of previously executed commands. Press cmd-l to re-focus command input.
terminal-input-ai-command-search-hint = Type '#' for AI command suggestions
terminal-input-run-commands-hint = Run commands
terminal-input-agent-hint = Run a command or ask an agent…
terminal-input-steer-agent-hint = Steer the running agent
terminal-input-steer-agent-backspace-hint = Steer the running agent, or backspace to exit
terminal-input-follow-up-hint = Ask a follow up
terminal-input-follow-up-backspace-hint = Ask a follow up, or backspace to exit
terminal-input-search-queries = Search queries
terminal-input-search-queries-rewind = Search queries to rewind to
terminal-input-search-conversations = Search conversations
terminal-input-search-skills = Search skills
terminal-input-search-models = Search models
terminal-input-search-profiles = Search profiles
terminal-input-search-commands = Search commands
terminal-input-search-prompts = Search prompts
terminal-input-search-indexed-repos = Search indexed repos
terminal-input-search-plans = Search plans
terminal-input-choose-agent-model = Choose agent model
terminal-message-new-agent-conversation = {" "}new agent conversation
terminal-message-agent-for-new-conversation = /agent for new conversation
terminal-message-selected-text-attached = selected text attached as context
terminal-message-to-remove = {" "}to remove
terminal-message-to-dismiss = {" "}to dismiss
terminal-message-plan-with-agent = {" "}plan with agent
terminal-message-continue-conversation = {" "}to continue conversation
terminal-message-to-execute = {" "}to execute
terminal-message-to-send = {" "}to send
terminal-message-open-conversation-title = {" "}to open '{ $title }'
terminal-message-autodetected = {" "}(autodetected){" "}
terminal-message-to-override = {" "}to override
terminal-message-to-navigate = {" "}to navigate
terminal-message-to-cycle-tabs = {" "}to cycle tabs
terminal-message-to-select = {" "}to select
terminal-message-select-save-profile = {" "}select and save to profile
terminal-message-open-plan = {" "}open plan
terminal-starting-shell = Starting shell...
terminal-classic-ssh = Classic SSH
terminal-input-no-skills-found = No skills found
terminal-model-specs-title = Model Specs
terminal-model-specs-description = Zaplex's benchmarks for how well a model performs in our harness, the rate at which it consumes credits, and task speed.
terminal-model-specs-reasoning-level-title = Reasoning level
terminal-model-specs-reasoning-level-description = Increased reasoning levels consume more credits and have higher latency, but higher performance for complicated tasks.
terminal-model-auto-mode-title = Auto mode
terminal-model-auto-mode-description = Auto will select the best model for the task. Cost-efficiency optimizes for cost, Responsiveness optimizes for response speed.
terminal-model-banner-base-agent = You're using the base agent. Full terminal use models only apply to the full terminal use agent.
terminal-model-banner-full-terminal-agent = You're using the full terminal use agent. Base models only apply to the base agent.
terminal-filter-block-output-placeholder = Filter block output

# =============================================================================
# SECTION: object-surfaces (Owner: agent-i18n-remaining)
# Files: app/src/code_review/**, app/src/notebooks/**, app/src/workflows/**, app/src/drive/**
# =============================================================================

code-review-tooltip-show-file-navigation = Show file navigation
code-review-discard-changes = Discard changes
code-review-create-pr = Create PR
code-review-add-diff-set-context = Add diff set as context
code-review-show-saved-comment = Show saved comment
code-review-add-comment = Add comment
code-review-discard-all = Discard all
code-review-initialize-codebase = Initialize codebase
code-review-initialize-codebase-tooltip = Enables codebase indexing and WARP.md
code-review-open-repository = Open repository
code-review-open-repository-tooltip = Navigate to a repo and initialize it for coding
code-review-open-file = Open file
code-review-add-file-diff-context = Add file diff as context
code-review-copy-file-path = Copy file path
code-review-no-open-changes = No open changes
code-review-header-reviewing-changes = Reviewing code changes
code-review-search-diff-placeholder = Search diff sets or branches to compare…
code-review-one-comment = 1 Comment
code-review-copy-text = Copy text
code-review-file-level-comment-cannot-edit = File-level comments currently can't be edited.
code-review-outdated-comment-cannot-edit = Outdated comments can't be edited.
code-review-view-in-github = View in GitHub
notebook-menu-attach-active-session = Attach to active session
object-menu-open-on-desktop = Open on Desktop
notebook-tooltip-restore-from-trash = Restore notebook from trash
notebook-tooltip-copy-to-personal = Copy notebook contents into your personal workspace
notebook-copy-to-personal = Copy to Personal
notebook-tooltip-copy-to-clipboard = Copy notebook contents to your clipboard
notebook-copy-all = Copy All
object-toast-link-copied = Link copied to clipboard
drive-toast-finished-exporting = Finished exporting objects

# =============================================================================
# SECTION: remaining-settings-tabs-env (Owner: agent-i18n-remaining)
# Files: app/src/settings_view/**, app/src/tab_configs/**, app/src/env_vars/**
# =============================================================================

settings-environment-delete-button = Delete environment
settings-language-system-default = System default
settings-language-english = English
settings-language-german = German
tab-config-open-tab = Open Tab
tab-config-make-default = Make default
tab-config-already-default = Already the default
tab-config-edit-config = Edit config
tab-config-remove-title = Remove “{ $name }”?
tab-config-remove-body = This tab config will be permanently deleted. This can’t be undone.
env-vars-restore-tooltip = Restore environment variables from trash
env-vars-variables-label = Variables

# =============================================================================
# SECTION: onboarding-callout (Owner: agent-i18n-remaining)
# Files: crates/onboarding/src/callout/view.rs
# =============================================================================

onboarding-callout-meet-input-title = Meet the Zaplex input
onboarding-callout-meet-input-text-prefix = Your terminal input accepts both terminal commands and agent prompts and automatically detects which you're using. Use
onboarding-callout-meet-input-text-suffix = to lock the input to Agent mode (natural language) or Terminal mode (commands).
onboarding-callout-talk-agent-title = Talk to the agent
onboarding-callout-talk-agent-text = You can type in natural language to engage the agent. Submit the query below to start: What tests exist in this repo, how are they structured, and what do they cover?
onboarding-callout-skip = Skip
onboarding-callout-submit = Submit
onboarding-callout-finish = Finish
onboarding-callout-meet-terminal-title = Meet your terminal input
onboarding-callout-meet-updated-terminal-title = Meet your updated terminal input
onboarding-callout-meet-terminal-text-prefix = Run commands from the terminal, or use
onboarding-callout-meet-terminal-text-suffix = to start or send to the agent.
onboarding-callout-nl-overrides-title = Natural language overrides
onboarding-callout-nl-overrides-text-prefix = You can always override any auto-detection using
onboarding-callout-nl-support-title = Natural language support
onboarding-callout-nl-support-text-prefix = Natural language input is off by default. If enabled, you can type requests in plain English and Zaplex will autodetect queries for the agent. You can always override them using
onboarding-callout-enable-nl-detection = Enable Natural Language Detection
onboarding-callout-new-agent-title = Introducing Zaplex's new agent experience
onboarding-callout-new-agent-text = Agent conversations are now their own scoped view outside of your terminal. Simply hit ESC to return to the terminal at any point.
onboarding-callout-updated-agent-input-title = Updated agent input
onboarding-callout-updated-agent-input-project-text = Your agent input will detect natural language as well as commands by default. Use ! to lock the input in bash mode to write commands.\n\nSubmit the query below to have the agent initialize this project, or ⊗ to clear the input and start your own!
onboarding-callout-skip-initialization = Skip initialization
onboarding-callout-initialize = Initialize
onboarding-callout-updated-agent-input-text = Your agent input will detect natural language as well as commands by default. Use ! to lock the input in bash mode to write commands.
onboarding-callout-back-terminal = Back to terminal

# =============================================================================
# SECTION: language (Owner: foundation)
# Files: app/src/settings_view/appearance_page.rs (Language widget + restart modal)
# =============================================================================

language-widget-label = Language
language-widget-secondary = Restart Zaplex for the change to fully take effect.
language-restart-required-title = Language changed
language-restart-required-body = Zaplex's UI language has been updated. Some text will switch immediately, but a full restart is required for the change to take effect everywhere.

# =============================================================================
# SECTION: settings (Owner: agent-settings)
# Files: app/src/settings_view/**
# =============================================================================

# --- ANCHOR-SUB-MOD-NAV (agent-settings-mod) ---
# settings_view/mod.rs SettingsSection Display labels + context menu pane actions

# Sidebar / SettingsSection labels (Display impl)
settings-section-about = About
# Zaplex: settings-section-account removed alongside the Account settings page.
settings-section-mcp-servers = MCP Servers
settings-section-billing-and-usage = Billing and usage
settings-section-appearance = Appearance
settings-section-features = Features
settings-section-keybindings = Keyboard shortcuts
settings-section-referrals = Referrals
settings-section-shared-blocks = Shared blocks
settings-section-warp-drive = Zaplex Drive
settings-section-zaplexify = Shell & SSH
settings-section-network = Network
settings-section-cloud-sync = Cloud Sync
settings-section-ai = AI
settings-section-warp-agent = Zaplex Agent
settings-section-agent-profiles = Profiles
settings-section-agent-mcp-servers = MCP servers
settings-section-knowledge = Knowledge
settings-section-third-party-cli-agents = Third party CLI agents
settings-section-code = Code
settings-section-editor-and-code-review = Editor and Code Review
settings-section-cloud-environments = Environments
settings-section-oz-cloud-api-keys = Agent API Keys
settings-title = Settings

# Context menu items (split / close pane)
settings-pane-split-right = Split pane right
settings-pane-split-left = Split pane left
settings-pane-split-down = Split pane down
settings-pane-split-up = Split pane up
settings-pane-close = Close pane

# Debug toggle setting descriptions (command palette)
settings-debug-show-init-block = Show initialization block
settings-debug-hide-init-block = Hide initialization block
settings-debug-show-inband-blocks = Show in-band command blocks
settings-debug-hide-inband-blocks = Hide in-band command blocks

# --- ANCHOR-SUB-ABOUT (agent-settings-about) ---
# 此锚点下放 settings_view/about_page.rs + main_page.rs 字符串
# 命名前缀:settings-about-* / settings-main-*

# about_page.rs
settings-about-copyright = Copyright 2026 Zaplex
settings-about-automatic-updates-label = Automatic updates
settings-about-automatic-updates-description = When enabled, Zaplex checks for new versions in the background and downloads the installer to a local cache. The currently running Zaplex is not touched until you click "Install now" to launch the installer yourself.
settings-about-update-checking = Checking for updates…
settings-about-update-up-to-date = Zaplex is up to date.
settings-about-update-available = New version { $version } is available.
settings-about-update-downloading = Downloading { $version }… { $progress }
settings-about-update-downloading-init = Downloading { $version }…
settings-about-update-ready = { $version } is downloaded and ready to install.
settings-about-update-check-now = Check for updates
settings-about-update-open-release = Download from GitHub
settings-about-update-install-now = Install now
settings-about-update-install-hint-macos = The installer will open — drag Zaplex into your Applications folder to finish.
settings-about-update-install-hint-windows = The setup wizard will launch — follow the prompts to finish the upgrade.
settings-about-update-install-hint-linux = The AppImage will be replaced in place and Zaplex will restart.
settings-about-export-logs = Export logs…
settings-about-export-logs-description = Bundles recent app logs (and MCP / update logs when present) plus a diagnostic summary into a zip you choose where to save, so you can share it for troubleshooting.
settings-about-export-logs-success = Logs exported to { $path }
settings-about-export-logs-failure = Failed to export logs: { $error }

# Zaplex: main_page.rs (Account / version / autoupdate) strings removed alongside
# the Account settings page. The About page now owns version / update CTAs.


# --- ANCHOR-SUB-MCP (agent-settings-mcp) ---
# 此锚点下放 settings_view/mcp_servers_page.rs 字符串
# 命名前缀:settings-mcp-*
settings-mcp-page-title = MCP Servers
settings-mcp-logout-success-named = Successfully logged out of {$name} MCP server
settings-mcp-logout-success = Successfully logged out of MCP server
settings-mcp-install-modal-busy = Finish the current MCP install before opening another install link.
settings-mcp-unknown-server = Unknown MCP server '{$name}'
settings-mcp-install-from-link-failed = MCP server '{$name}' cannot be installed from this link.

# ---- destructive_mcp_confirmation_dialog.rs ----
settings-mcp-confirm-delete-local-title = Delete MCP server?
settings-mcp-confirm-delete-local-description = This will uninstall and remove this MCP server from this device.
settings-mcp-confirm-delete-shared-title = Delete MCP server?
settings-mcp-confirm-delete-shared-description = This removes the saved MCP server from this device.
settings-mcp-confirm-unshare-title = Remove saved MCP server?
settings-mcp-confirm-unshare-description = This removes the saved MCP server from this device.
settings-mcp-confirm-delete-button = Delete MCP
settings-mcp-confirm-remove-from-team-button = Remove saved copy
settings-mcp-confirm-cancel-button = Cancel

# ---- edit_page.rs ----
settings-mcp-edit-save = Save
settings-mcp-edit-edit-variables = Edit Variables
settings-mcp-edit-delete = Delete MCP
settings-mcp-edit-remove-from-team = Remove saved copy
settings-mcp-edit-editing-disabled-banner = This MCP server cannot be edited from this view.
settings-mcp-edit-add-new-title = Add New MCP Server
settings-mcp-edit-edit-named-title = Edit { $name } MCP Server
settings-mcp-edit-edit-title = Edit MCP Server
settings-mcp-edit-logout-tooltip = Log out
settings-mcp-edit-secrets-error = This MCP server contains secrets. Visit Settings > Privacy to modify your secret redaction settings.
settings-mcp-edit-no-server-error = No MCP Server specified.
settings-mcp-edit-multiple-servers-error = Cannot add multiple MCP servers while editing a single server.

# ---- installation_modal.rs ----
settings-mcp-install-modal-title = Install { $name }
settings-mcp-install-modal-source-shared = Saved preset
settings-mcp-install-modal-source-other-device = From another device
settings-mcp-install-modal-cancel = Cancel
settings-mcp-install-modal-install = Install
settings-mcp-install-modal-no-server = No MCP server selected

# ---- list_page.rs ----
settings-mcp-list-description = Add MCP servers to extend the Zaplex Agent's capabilities. MCP servers expose data sources or tools to agents through a standardized interface, essentially acting like plugins. Add a custom server, or use the presets to get started with popular servers.
settings-mcp-list-learn-more = Learn more.
settings-mcp-list-empty-state = Once you add a MCP server, it will be shown here.
settings-mcp-list-no-search-results = No search results found
settings-mcp-list-search-placeholder = Search MCP Servers
settings-mcp-list-add-button = Add
settings-mcp-list-file-based-toggle-label = Auto-spawn servers from third-party agents
settings-mcp-list-file-based-description = Automatically detect and spawn MCP servers from globally-scoped third-party AI agent configuration files (e.g. in your home directory). Servers detected inside a repository are never spawned automatically and must be enabled individually in the "Detected from" sections below.
settings-mcp-list-file-based-supported-providers = See supported providers.
settings-mcp-list-template-available-to-install = Available to install
settings-mcp-list-file-based-detected = Detected from config file
settings-mcp-list-toast-server-updated = MCP server updated
settings-mcp-list-section-my-mcps = My MCPs
settings-mcp-list-section-shared-by-warp-and-team = Available from Zaplex and { $name }
settings-mcp-list-section-shared-by-warp-and-other-devices = Shared by Zaplex and from other devices
settings-mcp-list-section-shared-from-warp = Shared from Zaplex
settings-mcp-list-section-detected-from = Detected from { $provider }
settings-mcp-list-chip-global = global
settings-mcp-list-chip-shared-by-creator = Shared by: { $creator }
settings-mcp-list-chip-shared-by-team-member = Saved preset
settings-mcp-list-chip-from-another-device = From another device

# ---- server_card.rs ----
settings-mcp-card-tooltip-show-logs = Show logs
settings-mcp-card-tooltip-log-out = Log out
settings-mcp-card-tooltip-share-server = Share server
settings-mcp-card-tooltip-edit = Edit
settings-mcp-card-tooltip-update-available = Server update available
settings-mcp-card-button-view-logs = View logs
settings-mcp-card-button-edit-config = Edit config
settings-mcp-card-button-set-up = Set up
settings-mcp-card-tools-none = No tools available
settings-mcp-card-tools-available = { $count } tools available
settings-mcp-card-status-offline = Offline
settings-mcp-card-status-starting = Starting server...
settings-mcp-card-status-authenticating = Authenticating...
settings-mcp-card-status-shutting-down = Shutting down...

# ---- update_modal.rs ----
settings-mcp-update-modal-default-name = Server
settings-mcp-update-modal-title = Update { $name }
settings-mcp-update-modal-description = This server has { $count } updates available, which would you like to proceed with?
settings-mcp-update-modal-publisher-another-device = another device
settings-mcp-update-modal-publisher-team-member = a local source
settings-mcp-update-modal-update-from = Update from { $publisher }
settings-mcp-update-modal-version = Version { $version }
settings-mcp-update-modal-cancel = Cancel
settings-mcp-update-modal-update = Update
settings-mcp-update-modal-no-updates = No updates available

# --- ANCHOR-SUB-PLATFORM (agent-settings-platform) ---
# 此锚点下放 settings_view/platform_page.rs 字符串
# 命名前缀:settings-platform-*
settings-platform-section-title = Agent API Keys
settings-platform-description = Create and manage API keys to allow local agents to access your Zaplex account.
    For more information, visit the
settings-platform-documentation-link = Documentation.
settings-platform-create-button = + Create API Key
settings-platform-modal-title-new = New API key
settings-platform-modal-title-save = Save your key
settings-platform-toast-deleted = API key deleted
settings-platform-column-name = Name
settings-platform-column-key = Key
settings-platform-column-scope = Scope
settings-platform-column-created = Created
settings-platform-column-last-used = Last used
settings-platform-column-expires-at = Expires at
settings-platform-value-never = Never
settings-platform-scope-personal = Personal
settings-platform-scope-team = Team
settings-platform-zero-state-title = No API Keys
settings-platform-zero-state-description = Create a key to manage external access to Zaplex
settings-platform-create-api-key-description-personal = This API key is tied to your user and can make requests against your Zaplex account.
settings-platform-create-api-key-description-team = This API key is tied to your team and can make requests on behalf of your team.
settings-platform-create-api-key-name-placeholder = Zaplex API Key
settings-platform-create-api-key-expiration-one-day = 1 day
settings-platform-create-api-key-expiration-thirty-days = 30 days
settings-platform-create-api-key-expiration-ninety-days = 90 days
settings-platform-create-api-key-label-type = Type
settings-platform-create-api-key-label-expiration = Expiration
settings-platform-create-api-key-error-no-current-team = Unable to create a team API key because there is no current team.
settings-platform-create-api-key-error-create-failed = Failed to create API key. Please try again.
settings-platform-create-api-key-secret-once = This secret key is shown only once. Copy and store it securely.
settings-platform-create-api-key-copied = Copied
settings-platform-create-api-key-done = Done
settings-platform-create-api-key-creating = Creating…
settings-platform-create-api-key-create = Create key
settings-platform-create-api-key-toast-secret-copied = Secret key copied.

# --- ANCHOR-SUB-KEYBINDINGS (agent-settings-keybindings) ---
settings-keybindings-search-placeholder = Search by name or by keys (ex. "cmd d")
settings-keybindings-conflict-warning = This shortcut conflicts with other keybinds
settings-keybindings-button-default = Default
settings-keybindings-button-cancel = Cancel
settings-keybindings-button-clear = Clear
settings-keybindings-button-save = Save
settings-keybindings-press-new-shortcut = Press new keyboard shortcut
settings-keybindings-description = Add your own custom keybindings to existing actions below.
settings-keybindings-use-prefix = Use
settings-keybindings-use-suffix = to reference these keybindings in a side pane at anytime.
settings-keybindings-not-synced-tooltip = Keyboard shortcuts are stored locally on this machine
settings-keybindings-subheader = Configure keyboard shortcuts
settings-keybindings-command-column = Command

# --- ANCHOR-SUB-REFERRALS (agent-settings-referrals) ---
settings-referrals-page-title = Invite a friend to Zaplex
settings-referrals-anonymous-header = Referral program is unavailable in local Zaplex builds
settings-referrals-sign-up = Unavailable locally
settings-referrals-link-label = Link
settings-referrals-email-label = Email
settings-referrals-link-error = Failed to load referral code.
settings-referrals-loading = Loading...
settings-referrals-copy-link-button = Copy link
settings-referrals-email-send-button = Send
settings-referrals-email-sending-button = Sending...
settings-referrals-link-copied-toast = Link copied.
settings-referrals-email-success-toast = Successfully sent emails.
settings-referrals-email-failure-toast = Failed to send emails. Please try again.
settings-referrals-email-empty-error = Please enter an email.
settings-referrals-email-invalid-error = Please ensure the following email is valid: { $email }
settings-referrals-reward-intro = Get exclusive Zaplex goodies when you refer someone*
settings-referrals-claimed-count-singular = Current referral
settings-referrals-claimed-count-plural = Current referrals
settings-referrals-terms-link = Certain restrictions apply.
settings-referrals-terms-contact = { " " }If you have any questions about the referral program, please contact referrals@warp.dev.
settings-referrals-reward-theme = Exclusive theme
settings-referrals-reward-keycaps = Keycaps + stickers
settings-referrals-reward-tshirt = T-shirt
settings-referrals-reward-notebook = Notebook
settings-referrals-reward-cap = Baseball cap
settings-referrals-reward-hoodie = Hoodie
settings-referrals-reward-hydroflask = Premium Hydro Flask
settings-referrals-reward-backpack = Backpack

# --- ANCHOR-SUB-ZAPLEXIFY (agent-settings-zaplexify) ---
settings-zaplexify-page-title = Shell & SSH
settings-zaplexify-description-prefix = Choose how Zaplex integrates subshells and SSH sessions: blocks, input modes and shell integration, plus finding hosts in ~/.ssh/config.
settings-zaplexify-learn-more = Learn more
settings-zaplexify-section-subshells = Subshells
settings-zaplexify-section-subshells-subtitle = Subshells supported: bash, zsh, and fish.
settings-zaplexify-section-ssh = SSH
settings-zaplexify-section-ssh-subtitle = Shell integration for interactive SSH sessions and hosts from ~/.ssh/config.
settings-zaplexify-added-commands = Added commands
settings-zaplexify-denylisted-commands = Denylisted commands
settings-zaplexify-denylisted-hosts = Denylisted hosts
settings-zaplexify-command-placeholder = command (supports regex)
settings-zaplexify-host-placeholder = host (supports regex)
settings-zaplexify-enable-ssh = Shell integration for SSH sessions
settings-zaplexify-install-ssh-extension = Install SSH extension
settings-zaplexify-install-ssh-extension-description = Controls the installation behavior for Zaplex's SSH extension when a remote host doesn't have it installed.
settings-zaplexify-use-tmux = Shell integration via tmux
settings-zaplexify-tmux-description = The tmux ssh wrapper works in many situations where the default one does not, but may require you to hit a button to start shell integration. Takes effect in new tabs.
settings-zaplexify-ssh-tmux-toggle-binding-label = SSH session detection for shell integration

# --- ANCHOR-SUB-NETWORK (network-settings) ---
# Global HTTP proxy settings page (see Issue #72).
settings-network-page-title = Network
settings-network-header = HTTP proxy
settings-network-description = Configure a global proxy for all outbound HTTP / WebSocket requests. Press Enter after editing a field to save.\nNew requests (connection tests, conversation loading, etc.) take effect immediately; long-lived clients constructed at startup (autoupdate, changelog) require an app restart.
settings-network-mode-label = Proxy mode
settings-network-mode-description = System follows OS / env vars (default); Custom uses the URL below; Off disables all proxying.
settings-network-mode-system = System
settings-network-mode-custom = Custom
settings-network-mode-off = Off
settings-network-url-label = Proxy URL
settings-network-url-placeholder = http://proxy.example.com:8080
settings-network-url-description = e.g. http://proxy.corp:8080
settings-network-username-label = Username
settings-network-username-placeholder = Username (optional)
settings-network-username-description = If the proxy requires Basic Auth, fill in the username here.
settings-network-password-label = Password
settings-network-password-placeholder = Password (saved to the OS keyring on submit)
settings-network-password-description = Submitted password is stored in the OS keyring (not in settings.toml).
settings-network-no-proxy-label = No-proxy list
settings-network-no-proxy-placeholder = localhost,127.0.0.1,.internal
settings-network-no-proxy-description = Comma-separated hosts.
settings-network-save = Save
settings-network-clear = Clear
settings-network-test-button = Test connection
settings-network-test-idle-tcp = Probes the proxy host:port via TCP. Tests reachability of the proxy itself, not internet egress — suitable for intranet-only proxies.
settings-network-test-idle-http = Sends a GET to {$url} through the current configuration. Tests internet egress.
settings-network-test-running = Testing…
settings-network-test-success-tcp = ✅ Proxy reachable ({$latency} ms)
settings-network-test-success-http = ✅ Internet reachable ({$latency} ms)
settings-network-test-failed-tcp = ❌ Cannot reach proxy: {$error}
settings-network-test-failed-http = ❌ Connection failed: {$error}

# --- ANCHOR-SUB-CLOUD-SYNC (agent-settings-cloud-sync) ---
# Cloud Sync settings page
settings-cloud-sync-description = Configure cloud synchronization via GitHub Gist. Your settings will be encrypted and stored as a secret Gist.
settings-cloud-sync-scope-note = Currently syncing SSH managed server configurations only.
settings-cloud-sync-token-label = Access Token
settings-cloud-sync-token-description = Personal access token with gist scope
settings-cloud-sync-token-placeholder = Enter access token...
settings-cloud-sync-secret-label = Sync Passphrase
settings-cloud-sync-secret-description = Encrypts SSH secrets independently of the transport token. Use the same passphrase on every device. For legacy recovery, download once with the original token, then upload again.
settings-cloud-sync-secret-placeholder = Enter sync passphrase...
settings-cloud-sync-operations-header = Sync Operations
settings-cloud-sync-upload-label = Upload
settings-cloud-sync-download-label = Download
settings-cloud-sync-status-header = Sync Status
settings-cloud-sync-local-version-label = Local version
settings-cloud-sync-last-time-label = Last sync time
settings-cloud-sync-last-platform-label = Last sync platform
settings-cloud-sync-local-version = Local version: {$version}
settings-cloud-sync-last-time = Last sync time: {$time}
settings-cloud-sync-last-platform = Last sync platform: {$platform}
settings-cloud-sync-na = N/A
settings-cloud-sync-never = Never
settings-cloud-sync-syncing-upload = Uploading to {$platform}...
settings-cloud-sync-syncing-download = Downloading from {$platform}...
settings-cloud-sync-success-upload = Upload to {$platform} successful (version v{$version})
settings-cloud-sync-success-download = Download from {$platform} successful (version v{$version})
settings-cloud-sync-already-up-to-date = Already up to date (v{$version}), no sync needed
settings-cloud-sync-failed = Failed: {$error}
settings-cloud-sync-conflict-status = Conflict: local v{$local} vs remote v{$remote}
settings-cloud-sync-conflict-status-equal = Versions are equal: local v{$local} = remote v{$remote}
settings-cloud-sync-token-not-configured = {$platform} Token not configured
settings-cloud-sync-secret-not-configured = Sync passphrase not configured
settings-cloud-sync-conflict-title = Version Conflict
settings-cloud-sync-conflict-description = Remote version (v{$remote}) is newer than local (v{$local}). Forcing upload will overwrite the remote data.
settings-cloud-sync-conflict-description-equal = Remote and local versions are identical. Forcing upload will overwrite the remote data.
settings-cloud-sync-force-upload = Force Upload
settings-cloud-sync-download-confirm-title = Confirm Download
settings-cloud-sync-download-confirm-description = Downloading will replace all local SSH server configurations with the remote version. This action cannot be undone.
settings-cloud-sync-download-confirm-button = Confirm Download
settings-cloud-sync-upload-confirm-title = Confirm Upload
settings-cloud-sync-upload-confirm-description = Uploading will overwrite all remote SSH server configurations with the local version. Gists do not keep history, so this action cannot be undone.
settings-cloud-sync-upload-confirm-button = Confirm Upload
settings-cloud-sync-clear = Clear
settings-cloud-sync-validating = Validating token...
settings-cloud-sync-token-valid = Token valid ({$username})
settings-cloud-sync-token-invalid = Invalid token: {$error}
settings-cloud-sync-auto-sync-label = Auto Sync
settings-cloud-sync-auto-sync-description = Automatically upload on config change and download on app startup

# --- ANCHOR-SUB-AI-PAGE (agent-settings-ai-page) ---
# Section / sub-headers
settings-ai-warp-agent-header = Zaplex Agent
settings-ai-active-ai-section = Active AI
settings-ai-input-section = Input
settings-ai-mcp-servers-section = MCP Servers
settings-ai-knowledge-section = Knowledge
settings-ai-voice-section = Voice
settings-ai-other-section = Other
settings-ai-third-party-cli-section = Third party CLI agents
settings-ai-experimental-section = Experimental
settings-ai-agents-header = Agents
settings-ai-profiles-header = Profiles
settings-ai-models-subheader = Models
settings-ai-permissions-subheader = Permissions
settings-ai-usage-header = Usage
settings-ai-credits-label = Credits

# Active AI toggle labels
settings-ai-next-command-label = Next Command
settings-ai-prompt-suggestions-label = Prompt Suggestions
settings-ai-suggested-code-banners-label = Suggested Code Banners
settings-ai-natural-language-autosuggestions-label = Natural Language Autosuggestions
settings-ai-git-operations-autogen-label = Commit & Pull Request Generation

# Permissions dropdown options
settings-ai-permission-agent-decides = Agent decides
settings-ai-permission-always-allow = Always allow
settings-ai-permission-always-ask = Always ask
settings-ai-permission-ask-on-first-write = Ask on first write
settings-ai-permission-read-only = Read only
settings-ai-permission-supervised = Supervised
settings-ai-permission-allow-specific-dirs = Allow in specific directories

# Permission row labels
settings-ai-apply-code-diffs = Apply code diffs
settings-ai-read-files = Read files
settings-ai-execute-commands = Execute commands
settings-ai-interact-running-commands = Interact with running commands
settings-ai-call-mcp-servers = Call MCP servers
settings-ai-command-denylist = Command denylist
settings-ai-command-denylist-description = Regular expressions to match commands that the Zaplex Agent should always ask permission to execute.
settings-ai-command-allowlist = Command allowlist
settings-ai-command-allowlist-description = Regular expressions to match commands that can be automatically executed by the Zaplex Agent.
settings-ai-directory-allowlist = Directory allowlist
settings-ai-directory-allowlist-description = Give the agent file access to certain directories.
settings-ai-mcp-allowlist = MCP allowlist
settings-ai-mcp-allowlist-description = Allow the Zaplex Agent to call these MCP servers.
settings-ai-mcp-denylist = MCP denylist
settings-ai-mcp-denylist-description = The Zaplex Agent will always ask for permission before calling any MCP servers on this list.
settings-ai-info-banner-managed-by-workspace = Some of your permissions are managed by your workspace.

# Models / Profiles
settings-ai-base-model = Base model
settings-ai-base-model-description = This model serves as the primary engine behind the Zaplex Agent. It powers most interactions and invokes other models for tasks like planning or code generation when necessary. Zaplex may automatically switch to alternate models based on model availability or for auxiliary tasks such as conversation summarization.
settings-ai-show-model-picker-in-prompt = Show model picker in prompt
settings-ai-codebase-context = Codebase Context
settings-ai-codebase-context-description = Allow the Zaplex Agent to generate an outline of your codebase that can be used for context. No code is ever stored on our servers.
settings-ai-add-profile = Add Profile
settings-ai-agents-description = Set the boundaries for how your Agent operates. Choose what it can access, how much autonomy it has, and when it must ask for your approval. You can also fine-tune behavior around natural language input, codebase awareness, and more.
settings-ai-profiles-description = Profiles let you define how your Agent operates — from the actions it can take and when it needs approval, to the models it uses for tasks like coding and planning. You can also scope them to individual projects.

# Anonymous / org gates
settings-ai-sign-up = Enable local AI
settings-ai-anonymous-create-account = Local AI features do not require an account.
settings-ai-org-enforced-tooltip = This option is enforced by your organization's settings and cannot be customized.
settings-ai-restricted-billing = Restricted due to billing issue
settings-ai-unlimited = Unlimited

# AI Input section
settings-ai-show-input-hint-text = Show input hint text
settings-ai-show-agent-tips = Show agent tips
settings-ai-show-agent-zero-state-hints = Show Agent shortcut hints
settings-ai-include-agent-commands-in-history = Include agent-executed commands in history
settings-ai-autodetect-agent-prompts = Autodetect agent prompts in terminal input
settings-ai-autodetect-terminal-commands = Autodetect terminal commands in agent input
settings-ai-incorrect-detection-question = Encountered an incorrect detection?
settings-ai-incorrect-detection-report = Let us know
settings-ai-natural-language-detection = Natural language detection
settings-ai-natural-language-denylist = Natural language denylist
settings-ai-natural-language-denylist-description = Commands listed here will never trigger natural language detection.
settings-ai-let-us-know = Let us know

# MCP Servers
settings-ai-learn-more = Learn more
settings-ai-add-server = Add a server
settings-ai-manage-mcp-servers = Manage MCP servers
settings-ai-file-based-mcp-toggle = Auto-spawn servers from third-party agents
settings-ai-file-based-mcp-supported-providers = See supported providers.
settings-ai-mcp-dropdown-header = Select MCP servers

# Knowledge / Rules
settings-ai-rules-label = Rules
settings-ai-suggested-rules-label = Suggested Rules
settings-ai-suggested-rules-description = Let AI suggest rules to save based on your interactions.
settings-ai-manage-rules = Manage rules
settings-ai-rules-description = Rules help the Zaplex Agent follow your conventions, whether for codebases or specific workflows.

# Voice
settings-ai-voice-input-label = Voice Input
settings-ai-voice-description-before-link = Voice input allows you to control Zaplex by speaking directly to your terminal (powered by{ " " }
settings-ai-voice-description-after-link = ).
settings-ai-thinking-show-collapse = Show & collapse
settings-ai-thinking-always-show = Always show
settings-ai-thinking-never-show = Never show
chip-editor-left-side = Left side
chip-editor-right-side = Right side
settings-ai-voice-key = Key for Activating Voice Input
settings-ai-voice-key-hint = Press and hold to activate.
settings-ai-voice-key-left = { $key } (Left)
settings-ai-voice-key-right = { $key } (Right)

# Other section
settings-ai-show-use-agent-footer = Show "Use Agent" footer
settings-ai-use-agent-footer-description = Shows hint to use the "Full Terminal Use"-enabled agent in long running commands.
settings-ai-show-conversation-history = Show conversation history in tools panel
settings-ai-thinking-display = Agent thinking display
settings-ai-thinking-display-description = Controls how reasoning/thinking traces are displayed.
settings-ai-conversation-layout-label = Preferred layout when opening existing agent conversations
settings-ai-conversation-layout-newtab = New Tab
settings-ai-conversation-layout-splitpane = Split Pane
settings-ai-toolbar-layout = Toolbar layout

# Third-party CLI agents
settings-ai-show-coding-agent-toolbar = Show coding agent toolbar
settings-ai-auto-show-rich-input = Auto show/hide Rich Input based on agent status
settings-ai-auto-show-rich-input-tooltip = Requires the Warp plugin for your coding agent
settings-ai-auto-open-rich-input = Auto open Rich Input when a coding agent session starts
settings-ai-auto-dismiss-rich-input = Auto dismiss Rich Input after prompt submission
settings-ai-toolbar-commands-label = Commands that enable the toolbar
settings-ai-toolbar-commands-description = Add regex patterns to show the coding agent toolbar for matching commands.
settings-ai-per-agent-section = Installed agents
settings-ai-per-agent-scanning = Looking for installed agents...
settings-ai-per-agent-empty = No installed CLI agents found.
settings-ai-per-agent-agent-col = Agent
settings-ai-per-agent-toolbar-col = Toolbar
settings-ai-per-agent-tab-menu-col = Tab menu
settings-ai-per-agent-titlebar-col = Title bar
settings-ai-live-agent-status = Live agent status
settings-ai-live-agent-status-description = Reliably detects working, waiting, and completion through local agent hooks.
settings-ai-live-agent-status-off = Off
settings-ai-live-agent-status-off-detail = Basic terminal status remains available.
settings-ai-live-agent-status-review = Review required
settings-ai-live-agent-status-review-detail = Hook installed; review it once in Codex under /hooks.
settings-ai-live-agent-status-partial-detail = Hook missing in { $missing } of { $total } accounts; turning it on installs it in all of them.
settings-ai-live-agent-status-installed = Installed
settings-ai-live-agent-status-installed-unverified-detail = Hook installed; status activity has not been verified yet.
settings-ai-live-agent-status-installed-detail = Native status hooks are active.
settings-ai-live-agent-status-error = Error
settings-ai-live-agent-status-privacy = Stays local: Zaplex only receives agent state, session ID, working directory, and tool name—never prompts, commands, or tool input.
settings-ai-coding-agent-other = Other
settings-ai-coding-agent-select-header = Select coding agent

# Experimental / Agent
settings-ai-cloud-agent-computer-use = Computer use in agents
settings-ai-cloud-agent-computer-use-description = Enable computer use in agent conversations started from the Zaplex app.

settings-ai-refresh = Refresh

# --- ANCHOR-SUB-FEATURES (agent-settings-features) ---
# settings_view/features_page.rs P0 + P1(category + toggle labels)
# 命名前缀:settings-features-*
settings-features-category-general = General
settings-features-category-session = Session
settings-features-category-keys = Keys
settings-features-category-text-editing = Text Editing
settings-features-category-terminal-input = Terminal Input
settings-features-category-terminal = Terminal
settings-features-category-notifications = Notifications
settings-features-category-workflows = Workflows
settings-features-category-system = System
settings-features-open-links-in-desktop = Open links in desktop app
settings-features-open-links-in-desktop-tooltip = Automatically open links in desktop app whenever possible.
settings-features-restore-session = Restore windows, tabs, and panes on startup
settings-features-persist-conversations = Save agent conversations to local history
settings-features-show-sticky-command-header = Show sticky command header
settings-features-show-link-tooltip = Show tooltip on click on links
settings-features-show-quit-warning = Show warning before quitting/logging out
settings-features-quit-on-last-window-closed = Quit when all windows are closed
settings-features-show-changelog-after-update = Show changelog toast after updates
settings-features-mouse-scroll-multiplier = Lines scrolled by mouse wheel interval
settings-features-auto-open-code-review = Auto open code review panel
settings-features-max-rows-per-block = Maximum rows in a block
settings-features-ssh-wrapper = Zaplex SSH Wrapper
settings-features-ssh-auto-discovery = Suggest hosts from ~/.ssh/config when adding
settings-features-receive-desktop-notifications = Receive desktop notifications from Zaplex
settings-features-confirm-close-shared-session = Confirm before closing read-only session
settings-features-global-hotkey-label = Global hotkey:
settings-features-global-hotkey-not-supported-on-wayland = Not supported on Wayland.
settings-features-autocomplete-symbols = Autocomplete quotes, parentheses, and brackets
settings-features-error-underlining = Error underlining for commands
settings-features-syntax-highlighting = Syntax highlighting for commands
settings-features-completions-while-typing = Open completions menu as you type
settings-features-command-corrections = Suggest corrected commands
settings-features-expand-aliases = Expand aliases as you type
settings-features-middle-click-paste = Middle-click to paste
settings-features-vim-mode = Edit code and commands with Vim keybindings
settings-features-at-context-menu = Enable '@' context menu in terminal mode
settings-features-slash-commands-in-terminal = Enable slash commands in terminal mode
settings-features-outline-codebase-symbols = Outline codebase symbols for '@' context menu
settings-features-show-input-message-bar = Show terminal input message line
settings-features-show-autosuggestion-hint = Show autosuggestion keybinding hint
settings-features-show-autosuggestion-ignore = Show autosuggestion ignore button
settings-features-enable-mouse-reporting = Enable Mouse Reporting
settings-features-enable-scroll-reporting = Enable Scroll Reporting
settings-features-enable-focus-reporting = Enable Focus Reporting
settings-features-use-audible-bell = Use Audible Bell
settings-features-double-click-smart-selection = Double-click smart selection
settings-features-show-help-block-in-new-sessions = Show help block in new sessions
settings-features-copy-on-select = Copy on select
settings-features-show-global-workflows-in-command-search = Show Global Workflows in Command Search (ctrl-r)
settings-features-linux-selection-clipboard = Honor linux selection clipboard
settings-features-prefer-low-power-gpu = Prefer rendering new windows with integrated GPU (low power)
settings-features-use-wayland = Use Wayland for window management
settings-features-use-wayland-tooltip = Enables the use of Wayland
settings-features-ctrl-tab-behavior-label = Ctrl+Tab behavior:
settings-features-extra-meta-key-left-mac = Left Option key is Meta
settings-features-extra-meta-key-right-mac = Right Option key is Meta
settings-features-extra-meta-key-left-other = Left Alt key is Meta
settings-features-extra-meta-key-right-other = Right Alt key is Meta
settings-features-default-shell-header = Default shell for new sessions
settings-features-working-directory-header = Working directory for new sessions
settings-features-notify-password-prompt = Notify when a command is waiting for a password
settings-features-play-notification-sounds = Play notification sounds
settings-features-default-session-mode = Default mode for new sessions
settings-features-block-rows-description = Setting the limit above 100k lines may impact performance. Maximum rows supported is { $max_rows }.
settings-features-tab-key-behavior = Tab key behavior
settings-features-graphics-backend-label = Preferred graphics backend
settings-features-graphics-backend-current = Current backend: { $backend }
settings-features-working-dir-home = Home directory
settings-features-working-dir-previous = Previous session's directory
settings-features-working-dir-custom = Custom directory
settings-features-undo-close-enable = Enable reopening of closed sessions
settings-features-undo-close-grace-period = Grace period (seconds)
settings-features-configure-global-hotkey = Configure Global Hotkey
settings-features-make-default-terminal = Make Zaplex the default terminal
settings-features-pin-top = Pin to top
settings-features-pin-bottom = Pin to bottom
settings-features-pin-left = Pin to left
settings-features-pin-right = Pin to right
settings-features-default-option = Default
settings-features-tab-behavior-completions = Open completions menu
settings-features-tab-behavior-autosuggestions = Accept autosuggestion
settings-features-tab-behavior-user-defined = User defined
settings-features-new-tab-placement-all = After all tabs
settings-features-new-tab-placement-current = After current tab
settings-features-width-percent = Width %
settings-features-height-percent = Height %
settings-features-autohide-on-focus-loss = Autohides on loss of keyboard focus
settings-features-long-running-prefix = When a command takes longer than
settings-features-long-running-suffix = seconds to complete
settings-features-keybinding-label = Keybinding
settings-features-click-set-global-hotkey = Click to set global hotkey
settings-features-cancel = Cancel
settings-features-save = Save
settings-features-press-new-shortcut = Press new keyboard shortcut
settings-features-change-keybinding = Change keybinding
settings-features-active-screen = Active Screen
settings-features-wayland-window-restore-warning = Window positions won't be restored on Wayland.
settings-features-see-docs = See docs.
settings-features-allowed-values-1-20 = Allowed Values: 1-20
settings-features-supports-floating-1-20 = Supports floating point values between 1 and 20.
settings-features-auto-open-code-review-description = When this setting is on, the code review panel will open on the first accepted diff of a conversation
settings-features-default-terminal-current = Zaplex is the default terminal
settings-features-takes-effect-new-sessions = This change will take effect in new sessions
settings-features-vim-system-clipboard = Set unnamed register as system clipboard
settings-features-vim-status-bar = Show Vim status bar
settings-features-tab-behavior-right-arrow-accepts = → accepts autosuggestions.
settings-features-tab-behavior-key-accepts = { $keybinding } accepts autosuggestions.
settings-features-completions-open-while-typing-sentence = Completions open as you type.
settings-features-completions-open-while-typing-or-key = Completions open as you type (or { $keybinding }).
settings-features-open-completions-unbound = Opening the completion menu is unbound.
settings-features-tab-behavior-key-opens-completions = { $keybinding } opens completion menu.
settings-features-word-characters-label = Characters considered part of a word
settings-features-new-tab-placement = New tab placement
settings-features-linux-selection-clipboard-tooltip = Whether the Linux primary clipboard should be supported.
settings-features-changes-apply-new-windows = Changes will apply to new windows.
settings-features-wayland-description = Enabling this setting disables global hotkey support. When disabled, text may be blurry if your Wayland compositor is using fraction scaling (ex: 125%).
settings-features-restart-warp-to-apply = Restart Zaplex for changes to take effect.

# --- ANCHOR-SUB-SETTINGS-PAGE-NAV (agent-settings-page-nav) ---
# 此锚点下放 settings_view/{settings_page,nav,delete_environment_confirmation_dialog,directory_color_add_picker,pane_manager}.rs 字符串
# 命名前缀:settings-page-* / settings-nav-* / settings-confirm-* / settings-color-picker-*

# ---- settings_page.rs ----
settings-page-info-icon-tooltip = Click to learn more in docs
settings-page-local-only-icon-tooltip = This setting is not synced to your other devices
settings-page-reset-to-default = Reset to default

# ---- delete_environment_confirmation_dialog.rs ----
settings-confirm-cancel = Cancel
settings-confirm-delete-environment-button = Delete environment
settings-confirm-delete-environment-title = Delete environment?
settings-confirm-delete-environment-description = Are you sure you want to remove the { $name } environment?

# ---- directory_color_add_picker.rs ----
settings-color-picker-add-directory-footer = + Add directory…
settings-color-picker-add-directory-color = Add directory color

# ---- settings_file_footer.rs ----
settings-footer-open-file = Open settings file
settings-footer-alert-open-file = Open file
ask-agent-none-installed = No coding agent found. Install one (Claude Code or Codex) and it will appear here.
settings-footer-alert-fix-with-agent = Fix with { $agent }
settings-footer-alert-fix-with-oz = Fix with AI

# --- ANCHOR-SUB-CODE (agent-settings-code) ---
settings-code-auto-open-review-panel = Auto open code review panel
settings-code-auto-open-review-panel-desc = When this setting is on, the code review panel will open on the first accepted diff of a conversation
settings-code-show-code-review-button = Show code review button
settings-code-show-code-review-button-desc = Show a button in the top right of the window to toggle the code review panel.
settings-code-show-diff-stats = Show diff stats on code review button
settings-code-show-diff-stats-desc = Show lines added and removed counts on the code review button.
settings-code-project-explorer = Project explorer
settings-code-project-explorer-desc = Adds an IDE-style project explorer / file tree to the left side tools panel.
settings-code-global-search = Global file search
settings-code-global-search-desc = Adds global file search to the left side tools panel.

# --- ANCHOR-SUB-EXEC-MODAL-BLOCKS (agent-settings-misc) ---
# ---- execution_profile_view ----
settings-exec-profile-edit-button = Edit
settings-exec-profile-auto = Auto
settings-exec-profile-section-models = MODELS
settings-exec-profile-section-permissions = PERMISSIONS
settings-exec-profile-base-model = Base model:
settings-exec-profile-full-terminal-use = Full terminal use:
settings-exec-profile-computer-use = Computer use:
settings-exec-profile-apply-code-diffs = Apply code diffs:
settings-exec-profile-read-files = Read files:
settings-exec-profile-execute-commands = Execute commands:
settings-exec-profile-interact-running-commands = Interact with running commands:
settings-exec-profile-ask-questions = Ask questions:
settings-exec-profile-call-mcp-servers = Call MCP servers:
settings-exec-profile-call-web-tools = Call web tools:
settings-exec-profile-chips-none = None
settings-exec-profile-perm-agent-decides = Agent decides
settings-exec-profile-perm-always-allow = Always allow
settings-exec-profile-perm-always-ask = Always ask
settings-exec-profile-perm-unknown = Unknown
settings-exec-profile-perm-ask-on-first-write = Ask on first write
settings-exec-profile-perm-never = Never
settings-exec-profile-perm-never-ask = Never ask
settings-exec-profile-perm-ask-unless-auto-approve = Ask unless auto-approve
settings-exec-profile-perm-on = On
settings-exec-profile-perm-off = Off
settings-exec-profile-directory-allowlist = Directory allowlist:
settings-exec-profile-command-allowlist = Command allowlist:
settings-exec-profile-command-denylist = Command denylist:
settings-exec-profile-mcp-allowlist = MCP allowlist:
settings-exec-profile-mcp-denylist = MCP denylist:

# ---- execution_profile_editor (Profile Editor pane) ----
settings-exec-profile-editor-header = Profile Editor
settings-exec-profile-editor-title = Edit Profile
settings-exec-profile-editor-name-label = Name
settings-exec-profile-editor-default-name-info = Default profile name cannot be changed.
settings-exec-profile-editor-workspace-override-tooltip = This option is enforced by your organization's settings and cannot be customized.
settings-exec-profile-editor-section-models = MODELS
settings-exec-profile-editor-section-permissions = PERMISSIONS
settings-exec-profile-editor-base-model = Base model
settings-exec-profile-editor-base-model-desc = This model serves as the primary engine behind the agent. It powers most interactions and invokes other models for tasks like planning or code generation when necessary. Zaplex may automatically switch to alternate models based on model availability or for auxiliary tasks such as conversation summarization.
settings-exec-profile-editor-full-terminal-use-model = Full terminal use model
settings-exec-profile-editor-full-terminal-use-model-desc = The model used when the agent operates inside interactive terminal applications like database shells, debuggers, REPLs, or dev servers—reading live output and writing commands to the PTY.
settings-exec-profile-editor-computer-use-model = Computer use model
settings-exec-profile-editor-computer-use-model-desc = The model used when the agent takes control of your computer to interact with graphical applications through mouse movements, clicks, and keyboard input.
settings-exec-profile-editor-apply-code-diffs = Apply code diffs
settings-exec-profile-editor-read-files = Read files
settings-exec-profile-editor-execute-commands = Execute commands
settings-exec-profile-editor-interact-running-commands = Interact with running commands
settings-exec-profile-editor-computer-use = Computer use
settings-exec-profile-editor-ask-questions = Ask questions
settings-exec-profile-editor-call-mcp-servers = Call MCP servers
settings-exec-profile-editor-call-web-tools = Call web tools
settings-exec-profile-editor-call-web-tools-desc = The agent may use web search when helpful for completing tasks.
settings-exec-profile-editor-directory-allowlist = Directory allowlist
settings-exec-profile-editor-directory-allowlist-desc = Give the agent file access to certain directories.
settings-exec-profile-editor-command-allowlist = Command allowlist
settings-exec-profile-editor-command-allowlist-desc = Regular expressions to match commands that can be automatically executed by the agent.
settings-exec-profile-editor-command-denylist = Command denylist
settings-exec-profile-editor-command-denylist-desc = Regular expressions to match commands that the agent should always ask permission to execute.
settings-exec-profile-editor-mcp-allowlist = MCP allowlist
settings-exec-profile-editor-mcp-allowlist-desc = MCP servers that are allowed to be called by the agent.
settings-exec-profile-editor-mcp-denylist = MCP denylist
settings-exec-profile-editor-mcp-denylist-desc = MCP servers that are not allowed to be called by the agent.

# ---- agent_assisted_environment_modal ----
settings-env-modal-add-repo = Add repo
settings-env-modal-cancel = Cancel
settings-env-modal-create-environment = Create environment
settings-env-modal-selected-repos = Selected repos
settings-env-modal-no-repos-selected = No repos selected yet
settings-env-modal-available-repos = Available indexed repos
settings-env-modal-loading = Loading locally indexed repos…
settings-env-modal-empty-no-indexed = No locally indexed repos found yet. Index a repo, then try again.
settings-env-modal-unavailable-build = Local repo selection is unavailable in this build.
settings-env-modal-all-selected = All locally indexed repos are already selected.
settings-env-modal-unknown-repo-name = (unknown)
settings-env-modal-not-git-repo = Selected folder is not a Git repository: { $path }
settings-env-modal-no-directory-selected = No directory selected
settings-env-modal-dialog-title = Select repos for your environment
settings-env-modal-dialog-description-indexed = Select locally indexed repos to provide context for the environment creation agent.
settings-env-modal-dialog-description-default = Select repos to provide context for the environment creation agent.

# ---- show_blocks_view ----
settings-show-blocks-page-title = Shared blocks
settings-show-blocks-unshare-menu-item = Unshare
settings-show-blocks-copy-link = Copy link
settings-show-blocks-deleting = Deleting...
settings-show-blocks-executed-on = Executed on: { $time }
settings-show-blocks-empty = You don't have any shared blocks yet.
settings-show-blocks-loading = Getting blocks...
settings-show-blocks-load-failed = Failed to load blocks. Please try again.
settings-show-blocks-link-copied = Link copied.
settings-show-blocks-unshare-success = Block was successfully unshared.
settings-show-blocks-unshare-failed = Failed to unshare block. Please try again.
settings-show-blocks-confirm-dialog-title = Unshare block
settings-show-blocks-confirm-dialog-text = Are you sure you want to unshare this block?

    It will no longer be accessible by link and will be permanently deleted from Zaplex servers.
settings-show-blocks-confirm-cancel = Cancel
settings-show-blocks-confirm-unshare = Unshare

# --- ANCHOR-SUB-APPEARANCE (agent-settings-appearance) ---
# 此锚点下放 settings_view/appearance_page.rs 剩余字符串(不含已完成的 Language widget)
# 命名前缀:settings-appearance-*

# Categories
settings-appearance-category-themes = Themes
settings-appearance-category-language = Language
settings-appearance-category-icon = Icon
settings-appearance-category-window = Window
settings-appearance-category-input = Input
settings-appearance-category-panes = Panes
settings-appearance-category-blocks = Blocks
settings-appearance-category-text = Text
settings-appearance-category-cursor = Cursor
settings-appearance-category-tabs = Tabs
settings-appearance-category-fullscreen-apps = Full-screen Apps

# Theme widget
settings-appearance-theme-create-custom = Create your own custom theme
settings-appearance-theme-mode-light = Light
settings-appearance-theme-mode-dark = Dark
settings-appearance-theme-mode-current = Current theme
settings-appearance-theme-sync-os-label = Sync with OS
settings-appearance-theme-sync-os-description = Automatically switch between light and dark themes when your system does.

# Custom App Icon widget
settings-appearance-custom-icon-label = Customize your app icon
settings-appearance-custom-icon-bundle-warning = Changing the app icon requires the app to be bundled.
settings-appearance-custom-icon-restart-warning = You may need to restart Zaplex for MacOS to apply the preferred icon style.

# Window widgets
settings-appearance-window-custom-size-label = Open new windows with custom size
settings-appearance-window-columns-label = Columns
settings-appearance-window-rows-label = Rows
settings-appearance-window-opacity-label = Window Opacity:
settings-appearance-window-opacity-value = Window Opacity: { $value }
settings-appearance-window-opacity-not-supported = Transparency is not supported with your graphics drivers.
settings-appearance-window-opacity-graphics-warning = The selected graphics settings may not support rendering transparent windows.
settings-appearance-window-opacity-graphics-warning-hint = Try changing the settings for the graphics backend or integrated GPU in Features > System.
settings-appearance-window-blur-radius = Window Blur Radius: { $value }
settings-appearance-window-blur-texture-label = Use Window Blur (Acrylic texture)
settings-appearance-window-blur-texture-not-supported = The selected hardware may not support rendering transparent windows.
settings-appearance-tools-panel-consistent-label = Tools panel visibility is consistent across tabs

# Input
settings-appearance-input-type-label = Input type
settings-appearance-input-type-warp = Zaplex
settings-appearance-input-type-shell = Shell (PS1)
settings-appearance-input-position-label = Input position
settings-appearance-input-mode-pinned-bottom = Pin to the bottom (Zaplex mode)
settings-appearance-input-mode-pinned-top = Pin to the top (Reverse mode)
settings-appearance-input-mode-waterfall = Start at the top (Classic mode)

# Panes
settings-appearance-pane-dim-inactive-label = Dim inactive panes
settings-appearance-pane-focus-follows-mouse-label = Focus follows mouse

# Blocks
settings-appearance-block-compact-label = Compact mode
settings-appearance-block-jump-bottom-label = Show Jump to Bottom of Block button
settings-appearance-block-show-dividers-label = Show block dividers

# Text / Fonts
settings-appearance-font-agent-label = Agent font
settings-appearance-font-match-terminal = Match terminal
settings-appearance-font-ui-label = UI font
settings-appearance-font-terminal-label = Terminal font
settings-appearance-font-view-all-system = View all available system fonts
settings-appearance-font-weight-label = Font weight
settings-appearance-font-size-label = Font size (px)
settings-appearance-font-size-invalid = Enter a whole number from { $min } to { $max }. The current font size is unchanged. Press Escape to restore it.
settings-appearance-font-line-height-label = Line height
settings-appearance-font-reset-default = Reset to default
settings-appearance-font-notebook-size-label = Notebook font size
settings-appearance-markdown-heading-scale-label = Markdown heading font scale
settings-appearance-markdown-heading-scale-description = Scale is relative to the monospace (terminal) font size. Actual size = monospace font size × scale
settings-appearance-markdown-heading-h1-label = H1 scale
settings-appearance-markdown-heading-h2-label = H2 scale
settings-appearance-markdown-heading-h3-label = H3 scale
settings-appearance-markdown-heading-h4-label = H4 scale
settings-appearance-markdown-heading-h5-label = H5 scale
settings-appearance-markdown-heading-h6-label = H6 scale
settings-appearance-font-thin-strokes-label = Use thin strokes
settings-appearance-font-thin-strokes-never = Never
settings-appearance-font-thin-strokes-low-dpi = On low-DPI displays
settings-appearance-font-thin-strokes-high-dpi = On high-DPI displays
settings-appearance-font-thin-strokes-always = Always
settings-appearance-font-min-contrast-label = Enforce minimum contrast
settings-appearance-font-min-contrast-always = Always
settings-appearance-font-min-contrast-named-only = Only for named colors
settings-appearance-font-min-contrast-never = Never
settings-appearance-font-ligatures-label = Show ligatures in terminal
settings-appearance-font-ligatures-perf-tooltip = Ligatures may reduce performance

# Cursor
settings-appearance-cursor-type-label = Cursor type
settings-appearance-cursor-disabled-vim = Cursor type is disabled in Vim mode
settings-appearance-cursor-blink-label = Blinking cursor

# Tabs
settings-appearance-tab-close-position-label = Tab close button position
settings-appearance-tab-close-position-right = Right
settings-appearance-tab-close-position-left = Left
settings-appearance-tab-show-indicators-label = Show tab indicators
settings-appearance-tab-show-code-review-label = Show code review button
settings-appearance-tab-preserve-active-color-label = Preserve active tab color for new tabs
settings-appearance-tab-vertical-layout-label = Use vertical tab layout
settings-appearance-tab-show-vertical-panel-in-restored-windows-label = Show vertical tabs panel in restored windows
settings-appearance-tab-show-vertical-panel-in-restored-windows-description = When enabled, reopening or restoring a window opens the vertical tabs panel even if it was closed when the window was last saved.
settings-appearance-tab-show-title-bar-search-bar-label = Show search bar in title bar
settings-appearance-tab-show-title-bar-search-bar-description = Show the "Search sessions, agents, files…" search bar in the middle of the title bar; click to open the command palette. Disable to leave the slot empty. Only applies to vertical tabs layout.
workspace-title-bar-search-placeholder = Search sessions, agents, files...
settings-appearance-tab-use-prompt-as-title-label = Use latest user prompt as conversation title in tab names
settings-appearance-tab-use-prompt-as-title-description = Show the latest user prompt instead of the generated conversation title for built-in AI and third-party agent sessions in vertical tabs.
settings-appearance-tab-toolbar-layout-label = Header toolbar layout
settings-appearance-tab-directory-colors-label = Directory tab colors
settings-appearance-tab-directory-colors-description = Automatically color tabs based on the directory or repo you're working in.
settings-appearance-tab-directory-color-default-tooltip = Default (no color)
settings-appearance-zen-mode-label = Show the tab bar
settings-appearance-zen-decoration-always = Always
settings-appearance-zen-decoration-windowed = When windowed
settings-appearance-zen-decoration-on-hover = Only on hover

# Full-screen apps
settings-appearance-alt-screen-padding-label = Use custom padding in alt-screen
settings-appearance-alt-screen-uniform-padding-label = Uniform padding (px)

# Zoom
settings-appearance-zoom-label = Zoom
settings-appearance-zoom-secondary = Adjusts the default zoom level across all windows

# --- ANCHOR-SUB-ENVIRONMENTS (agent-settings-environments) ---
settings-environments-page-title = Environments
settings-environments-page-description = Environments define where your ambient agents run. Set one up in minutes via GitHub (recommended), Zap-assisted setup, or manual configuration.
settings-environments-search-placeholder = Search environments...
settings-environments-no-matches = No environments match your search.
settings-environments-section-personal = Personal
settings-environments-section-team-default = Provided by Zaplex and this device
settings-environments-section-team-named = Shared by Zaplex and { $team }
settings-environments-env-id-prefix = Env ID: { $id }
settings-environments-detail-image = Image: { $image }
settings-environments-detail-repos = Repos: { $repos }
settings-environments-detail-setup-commands = Setup commands: { $commands }
settings-environments-last-edited = Last edited: { $time }
settings-environments-last-used = Last used: { $time }
settings-environments-last-used-never = Last used: never
settings-environments-view-my-runs = View my runs
settings-environments-tooltip-share = Share
settings-environments-tooltip-edit = Edit
settings-environments-empty-header = You haven’t set up any environments yet.
settings-environments-empty-subheader = Choose how you’d like to set up your environment:
settings-environments-empty-quick-setup-title = Quick setup
settings-environments-empty-suggested-badge = Suggested
settings-environments-empty-quick-setup-subtitle = Select the GitHub repositories you’d like to work with and we’ll suggest a base image and config
settings-environments-empty-use-agent-title = Use the agent
settings-environments-empty-use-agent-subtitle = Choose a locally set up project and we’ll help you set up an environment based on it
settings-environments-button-loading = Loading...
settings-environments-button-retry = Retry
settings-environments-button-authorize = Authorize
settings-environments-button-get-started = Get started
settings-environments-button-launch-agent = Launch agent
settings-environments-toast-update-success = Successfully updated environment
settings-environments-toast-create-success = Successfully created environment
settings-environments-toast-delete-success = Environment deleted successfully
settings-environments-toast-share-success = Successfully shared environment
settings-environments-toast-share-failure = Failed to share environment with team
settings-environments-toast-create-not-logged-in = Unable to create environment: not logged in.
settings-environments-toast-save-not-found = Unable to save: environment no longer exists.
settings-environments-toast-share-no-team = Unable to share environment: you are not currently on a team.
settings-environments-toast-share-not-synced = Unable to share environment: environment is not yet synced.
settings-update-environment-name-placeholder = Environment name
settings-update-environment-docker-image-placeholder = e.g. python:3.11, node:20-alpine
settings-update-environment-repos-placeholder-authed = Enter repos (owner/repo format)
settings-update-environment-repos-placeholder-unauthenticated = Paste repo URL(s)
settings-update-environment-setup-command-placeholder = e.g. cd my-repo && pip install -r requirements.txt
settings-update-environment-description-placeholder = e.g., this environment is for all front end focused agents


# ---- AI page (settings_view/ai_page.rs) ----
settings-ai-title = AI
settings-ai-active-ai = Active AI
settings-ai-input-autodetection = terminal command autodetection in agent input
settings-ai-input-autodetection-legacy = natural language detection
settings-ai-next-command-description = Let AI suggest the next command to run based on your command history, outputs, and common workflows.
settings-ai-prompt-suggestions-description = Let AI suggest natural language prompts, as inline banners in the input, based on recent commands and their outputs.
settings-ai-suggested-code-banners-description = Let AI suggest code diffs and queries as inline banners in the blocklist, based on recent commands and their outputs.
settings-ai-natural-language-autosuggestions = Let AI suggest natural language autosuggestions, based on recent commands and their outputs.
settings-ai-git-operations-autogen-description = Let AI generate commit messages and pull request titles and descriptions.

# =============================================================================
# SECTION: ai (Owner: agent-ai)
# Files: app/src/ai/**, app/src/ai_assistant/**
# =============================================================================

# (placeholder — to be filled by agent-ai)

# =============================================================================
# SECTION: command-palette (Owner: agent-cmdpal)
# Files: app/src/command_palette.rs, app/src/palette/**
# =============================================================================

# (placeholder)

# =============================================================================
# SECTION: drive (Owner: agent-drive)
# Files: app/src/drive/**
# =============================================================================

# (placeholder)

# =============================================================================
# SECTION: workspace (Owner: agent-workspace)
# Files: app/src/workspace/**, app/src/workspaces/**
# =============================================================================

# (placeholder)

# =============================================================================
# SECTION: modal (Owner: agent-modal)
# Files: app/src/modal/**, app/src/prompt/**, app/src/quit_warning/**
# =============================================================================

# (placeholder)

# =============================================================================
# SECTION: auth (Owner: agent-auth)
# Files: app/src/auth/**
# =============================================================================

# (placeholder)

# =============================================================================
# SECTION: banner (Owner: agent-banner)
# Files: app/src/banner/**
# =============================================================================

banner-dont-show-again = Don't show me again

# =============================================================================
# SECTION: quit-warning (Owner: agent-quit-warning)
# Files: app/src/quit_warning/mod.rs
# =============================================================================

# ---- Dialog titles ----
quit-warning-title-pane = Close pane?
quit-warning-title-tab-singular = Close tab?
quit-warning-title-tab-plural = Close tabs?
quit-warning-title-window = Close window?
quit-warning-title-app = Quit Zaplex?
quit-warning-title-editor-tab = Save changes?

# ---- Buttons ----
quit-warning-button-confirm-close = Yes, close
quit-warning-button-confirm-quit = Yes, quit
quit-warning-button-save = Save
quit-warning-button-discard = Don't Save
quit-warning-button-show-processes = Show running processes
quit-warning-button-cancel = Cancel

# ---- Warning body lines ----
# Suffix appended to each warning line, indicating the scope.
quit-warning-suffix-tab = { " " }in this tab.
quit-warning-suffix-window = { " " }in this window.
quit-warning-suffix-pane = { " " }in this pane.
quit-warning-suffix-default = .

# Process info: "{count} process(es) running" with optional window/tab qualifier.
quit-warning-processes-running = You have { $count } { $count ->
        [one] process
       *[other] processes
    } running
quit-warning-processes-in-windows = { " " }in { $count } windows
quit-warning-processes-in-tabs = { " " }in { $count } tabs

# Shared sessions line.
quit-warning-shared-sessions = You are sharing { $count } { $count ->
        [one] session
       *[other] sessions
    }

# Unsaved code changes (generic scope).
quit-warning-unsaved-changes = You have unsaved file changes

# Unsaved code changes for a specific editor tab.
quit-warning-unsaved-editor-tab = Do you want to save the changes you made to { $file }? Your changes will be discarded if you don't save them.
quit-warning-unsaved-editor-tab-fallback-name = this file

# --- ANCHOR-SUB-RULES-PAGE (agent-rules-page) ---
# Manage Rules 页面(Zaplex Drive 中的 AI Fact Collection)。
rules-collection-name = Rules

# --- ANCHOR-SUB-KEYBINDING-DESC (agent-keybinding-descriptions) ---
# Description 文案 for keyboard binding entries shown in the Settings >
# Keyboard Shortcuts page and the command palette. Each key corresponds to
# a binding registered via `EditableBinding::new(name, description, action)`
# or `BindingDescription::new("…")`. The binding `name` (e.g.
# `workspace:open_settings_file`) is **not** translated — it is a protocol
# field used to persist user-customised shortcuts.

# Tabs / sessions
keybinding-desc-workspace-cycle-next-session = Switch to next tab
keybinding-desc-workspace-cycle-prev-session = Switch to previous tab
keybinding-desc-workspace-add-window = Create New Window
keybinding-desc-workspace-new-file = New File
keybinding-desc-workspace-zoom-in = Zoom In
keybinding-desc-workspace-zoom-out = Zoom Out
keybinding-desc-workspace-reset-zoom = Reset Zoom
keybinding-desc-workspace-increase-font-size = Increase font size
keybinding-desc-workspace-decrease-font-size = Decrease font size
keybinding-desc-workspace-reset-font-size = Reset font size to default
keybinding-desc-workspace-increase-zoom = Increase zoom level
keybinding-desc-workspace-decrease-zoom = Decrease zoom level
keybinding-desc-workspace-reset-zoom-level = Reset zoom level to default
keybinding-desc-workspace-save-launch-config = Save new launch configuration

# Project Explorer / panels
keybinding-desc-workspace-toggle-project-explorer = Toggle project explorer
keybinding-desc-workspace-toggle-project-explorer-menu = Project Explorer
keybinding-desc-workspace-show-theme-chooser = Open theme picker
keybinding-desc-workspace-toggle-tab-configs-menu = Open tab configs menu

# Switch to N-th tab
keybinding-desc-workspace-activate-1st-tab = Switch to 1st tab
keybinding-desc-workspace-activate-2nd-tab = Switch to 2nd tab
keybinding-desc-workspace-activate-3rd-tab = Switch to 3rd tab
keybinding-desc-workspace-activate-4th-tab = Switch to 4th tab
keybinding-desc-workspace-activate-5th-tab = Switch to 5th tab
keybinding-desc-workspace-activate-6th-tab = Switch to 6th tab
keybinding-desc-workspace-activate-7th-tab = Switch to 7th tab
keybinding-desc-workspace-activate-8th-tab = Switch to 8th tab
keybinding-desc-workspace-activate-last-tab = Switch to last tab
keybinding-desc-workspace-activate-prev-tab = Activate previous tab
keybinding-desc-workspace-activate-next-tab = Activate next tab

# Pane navigation
keybinding-desc-pane-group-navigate-prev = Activate previous pane
keybinding-desc-pane-group-navigate-next = Activate next pane

# Mouse / Notebooks / Workflows / Folders
keybinding-desc-workspace-toggle-mouse-reporting = Toggle Mouse Reporting
keybinding-desc-workspace-create-personal-notebook = Create a new personal notebook
keybinding-desc-workspace-create-personal-notebook-menu = New Personal Notebook
keybinding-desc-workspace-create-personal-workflow = Create a new personal workflow
keybinding-desc-workspace-create-personal-workflow-menu = New Personal Workflow
keybinding-desc-workspace-create-personal-folder = Create a new personal folder
keybinding-desc-workspace-create-personal-folder-menu = New Personal Folder

# New tab variants
keybinding-desc-workspace-new-tab = Create new tab
keybinding-desc-workspace-new-terminal-tab = New Terminal Tab
keybinding-desc-workspace-new-agent-tab = New Agent Tab
keybinding-desc-workspace-new-cloud-agent-tab = New Agent Tab
keybinding-desc-workspace-jump-to-next-waiting = Jump to next waiting agent
new-session-create-new-tab = Create New Tab
new-session-create-new-window = Create New Window
new-session-split-pane-down = Split Pane Down
new-session-split-pane-right = Split Pane Right
new-session-split-pane-up = Split Pane Up
new-session-split-pane-left = Split Pane Left
new-session-create-new-tab-with-shell = Create New Tab: { $shell }
new-session-create-new-window-with-shell = Create New Window: { $shell }
new-session-split-pane-with-shell = Split Pane { $direction }: { $shell }
new-session-direction-down = Down
new-session-direction-right = Right
new-session-direction-up = Up
new-session-direction-left = Left

# Left / right panel toggles
keybinding-desc-workspace-toggle-left-panel = Open Left Panel
keybinding-desc-workspace-toggle-right-panel = Toggle code review
keybinding-desc-workspace-toggle-right-panel-menu = Toggle Code Review
keybinding-desc-workspace-toggle-vertical-tabs = Toggle vertical tabs panel
keybinding-desc-workspace-toggle-vertical-tabs-menu = Toggle Vertical Tabs Panel
keybinding-desc-workspace-left-panel-agent-conversations = Left Panel: Agent conversations
keybinding-desc-workspace-left-panel-project-explorer = Left Panel: Project explorer
keybinding-desc-workspace-left-panel-global-search = Left Panel: Global search
keybinding-desc-workspace-left-panel-warp-drive = Left Panel: Zaplex Drive
keybinding-desc-workspace-left-panel-ssh-manager = Left Panel: Connections
keybinding-desc-workspace-left-panel-skill-manager = Left Panel: Skill Manager
keybinding-desc-workspace-open-global-search = Open global search
keybinding-desc-workspace-open-global-search-menu = Global Search
keybinding-desc-workspace-toggle-warp-drive = Toggle Zaplex Drive
keybinding-desc-workspace-toggle-warp-drive-menu = Zaplex Drive
keybinding-desc-workspace-toggle-conversation-list-view = Toggle Agent conversation list view
keybinding-desc-workspace-toggle-conversation-list-view-menu = Agent conversation list view
keybinding-desc-workspace-close-panel = Close focused panel

# Command palette / navigation
keybinding-desc-workspace-toggle-command-palette = Toggle command palette
keybinding-desc-workspace-toggle-command-palette-menu = Command Palette
keybinding-desc-workspace-toggle-navigation-palette = Toggle navigation palette
keybinding-desc-workspace-toggle-navigation-palette-menu = Navigation Palette
keybinding-desc-workspace-toggle-launch-config-palette = Launch configuration palette
keybinding-desc-workspace-toggle-files-palette = Toggle Files Palette
keybinding-desc-workspace-search-drive = Search Zaplex Drive
keybinding-desc-workspace-move-tab-left = Move tab left
keybinding-desc-workspace-move-tab-up = move tab up
keybinding-desc-workspace-move-tab-right = Move tab right
keybinding-desc-workspace-move-tab-down = move tab down

# Keybindings settings
keybinding-desc-workspace-toggle-keybindings-page = Toggle keyboard shortcuts
keybinding-desc-workspace-show-keybinding-settings = Open keybindings editor
keybinding-desc-workspace-toggle-block-snackbar = Toggle sticky command header

# Window / tab close
keybinding-desc-workspace-rename-active-tab = Rename the current tab
keybinding-desc-workspace-terminate-app = Quit Zaplex
keybinding-desc-workspace-close-window = Close Window
keybinding-desc-workspace-close-active-tab = Close the current tab
keybinding-desc-workspace-close-other-tabs = Close other tabs
keybinding-desc-workspace-close-tabs-right = Close tabs to the right
keybinding-desc-workspace-close-tabs-below = close tabs below

# Notifications
keybinding-desc-workspace-toggle-notifications-on = Turn notifications on
keybinding-desc-workspace-toggle-notifications-off = Turn notifications off

# Updates / changelog
keybinding-desc-workspace-update-and-relaunch = Install update and relaunch
keybinding-desc-workspace-check-for-updates = Check for updates
keybinding-desc-workspace-view-changelog = View latest changelog

# Resource center / Drive export / CLI
keybinding-desc-workspace-toggle-resource-center = Toggle resource center
keybinding-desc-workspace-export-all-warp-drive-objects = Export all Zaplex Drive objects
keybinding-desc-workspace-install-cli = Install Zaplex CLI command
keybinding-desc-workspace-uninstall-cli = Uninstall Zaplex CLI command

# AI assistant / agents
keybinding-desc-workspace-toggle-ai-assistant = Toggle Zaplex AI

# Env vars / prompts
keybinding-desc-workspace-create-personal-env-vars = Create new personal environment variables
keybinding-desc-workspace-create-personal-env-vars-menu = New Personal Environment Variables
keybinding-desc-workspace-create-personal-ai-prompt = Create a new personal prompt
keybinding-desc-workspace-create-personal-ai-prompt-menu = New Personal Prompt

# Focus / import
keybinding-desc-workspace-shift-focus-left = Switch Focus to Left Panel
keybinding-desc-workspace-shift-focus-right = Switch Focus to Right Panel
keybinding-desc-workspace-import-to-personal-drive = Import To Personal Drive

# Drive / repository / AI rules / MCP
keybinding-desc-workspace-open-repository = Open repository
keybinding-desc-workspace-open-repository-menu = Open Repository
keybinding-desc-workspace-open-ai-fact-collection = Open AI Rules
keybinding-desc-workspace-open-mcp-servers = Open MCP Servers
keybinding-desc-workspace-jump-to-latest-toast = Jump to latest agent task

# Settings pages
keybinding-desc-workspace-show-settings = Open Settings
keybinding-desc-workspace-show-settings-menu = Settings
# Zaplex: keybinding-desc-workspace-show-settings-account removed alongside the
# Account settings page.
keybinding-desc-workspace-show-settings-appearance = Open Settings: Appearance
keybinding-desc-workspace-show-settings-appearance-menu = Appearance...
keybinding-desc-workspace-show-settings-features = Open Settings: Features
keybinding-desc-workspace-show-settings-shared-blocks = Open Settings: Shared Blocks
keybinding-desc-workspace-show-settings-shared-blocks-menu = View Shared Blocks...
keybinding-desc-workspace-show-settings-keyboard-shortcuts = Open Settings: Keyboard Shortcuts
keybinding-desc-workspace-show-settings-keyboard-shortcuts-menu = Configure Keyboard Shortcuts...
keybinding-desc-workspace-show-settings-about = Open Settings: About
keybinding-desc-workspace-show-settings-about-menu = About Zaplex
keybinding-desc-workspace-show-settings-zaplexify = Open Settings: Shell & SSH
keybinding-desc-workspace-show-settings-zaplexify-menu = Configure Shell & SSH…
keybinding-desc-workspace-show-settings-ai = Open Settings: Agents
keybinding-desc-workspace-show-settings-code = Open Settings: Code
keybinding-desc-workspace-show-settings-referrals = Open Settings: Referrals
keybinding-desc-workspace-show-settings-environments = Open Settings: Environments
keybinding-desc-workspace-show-settings-mcp-servers = Open Settings: MCP Servers
keybinding-desc-workspace-open-settings-file = Open settings file

# Overflow menu / external links
keybinding-desc-workspace-link-to-slack = Join our Slack community (opens external link)
keybinding-desc-workspace-link-to-user-docs = View user docs (opens external link)
keybinding-desc-workspace-send-feedback = Send feedback (opens external link)
keybinding-desc-workspace-send-feedback-oz = Send feedback
keybinding-desc-workspace-view-logs = View Zaplex logs
keybinding-desc-workspace-link-to-privacy-policy = View privacy policy (opens external link)

# Input / terminal / project bindings (registered outside workspace/mod.rs)
keybinding-desc-input-edit-prompt = Edit Prompt
keybinding-desc-terminal-attach-block-as-context = Attach Selected Block as Agent Context
keybinding-desc-terminal-attach-text-as-context = Attach Selected Text as Agent Context
keybinding-desc-terminal-attach-as-context-menu = Attach Selection as Agent Context
keybinding-desc-workspace-init-project = Initiate project for warp
keybinding-desc-workspace-add-current-folder = Add current folder as project

# Workspace debug / crash / heap profile bindings
keybinding-desc-workspace-crash-macos = Crash the app (for testing local crash reporting)
keybinding-desc-workspace-crash-other = Crash the app (for testing local crash reporting)
keybinding-desc-workspace-log-review-comment-send-status = [Debug] Log review comment send status for active tab
keybinding-desc-workspace-panic = Trigger a panic (for testing local panic logging)
keybinding-desc-workspace-open-view-tree-debugger = Open view tree debugger
keybinding-desc-workspace-view-first-time-user-experience = [Debug] View first-time user experience
keybinding-desc-workspace-open-oz-launch-modal = [Debug] Open Agent Launch Modal
keybinding-desc-workspace-reset-oz-launch-modal-state = [Debug] Reset Agent Launch Modal State
keybinding-desc-workspace-open-attention-inbox = Open the attention inbox (Offene Punkte)
keybinding-desc-workspace-open-zap-launch-modal = [Debug] Open Zaplex Launch Modal
keybinding-desc-workspace-reset-zap-launch-modal-state = [Debug] Reset Zaplex Launch Modal State
keybinding-desc-workspace-install-opencode-warp-plugin = [Debug] Install OpenCode Warp plugin
keybinding-desc-workspace-use-local-opencode-warp-plugin = [Debug] Use local OpenCode Warp plugin (testing only)
keybinding-desc-workspace-open-session-config-modal = [Debug] Open Session Config Modal
keybinding-desc-workspace-start-hoa-onboarding-flow = [Debug] Start HOA Onboarding Flow
keybinding-desc-workspace-sample-process = Sample Process
keybinding-desc-workspace-dump-heap-profile = Dump heap profile (can only be done once)

# Terminal input bindings
keybinding-desc-input-show-network-log = Show Zaplex network log
keybinding-desc-input-clear-screen = Clear screen
keybinding-desc-input-toggle-classic-completions = (Experimental) Toggle classic completions mode
keybinding-desc-input-command-search = Command Search
keybinding-desc-input-history-search = History Search
keybinding-desc-input-open-completions-menu = Open completions menu
keybinding-desc-input-workflows = Workflows
keybinding-desc-input-open-ai-command-suggestions = Open AI Command Suggestions
keybinding-desc-input-new-agent-conversation = New agent conversation
keybinding-desc-input-trigger-auto-detection = Trigger Auto Detection
keybinding-desc-input-clear-and-reset-ai-context-menu-query = Clear and reset AI context menu query

# Terminal view bindings
keybinding-desc-terminal-alternate-paste = Alternate terminal paste
keybinding-desc-terminal-toggle-cli-agent-rich-input = Toggle CLI Agent Rich Input
keybinding-desc-terminal-zaplexify-subshell = Enable shell integration in the subshell
keybinding-desc-terminal-zaplexify-ssh-session = Enable shell integration in the SSH session
keybinding-desc-terminal-accept-prompt-suggestion = Accept Prompt Suggestion
keybinding-desc-terminal-cancel-process-windows = Copy text or cancel active process
keybinding-desc-terminal-cancel-process = Cancel active process
keybinding-desc-terminal-focus-input = Focus terminal input
keybinding-desc-terminal-paste = Paste
keybinding-desc-terminal-copy = Copy
keybinding-desc-terminal-reinput-commands = Reinput selected commands
keybinding-desc-terminal-reinput-commands-sudo = Reinput selected commands as root
keybinding-desc-terminal-find = Find in Terminal
keybinding-desc-terminal-select-bookmark-up = Select the closest bookmark up
keybinding-desc-terminal-select-bookmark-down = Select the closest bookmark down
keybinding-desc-terminal-open-block-context-menu = Open block context menu
keybinding-desc-terminal-toggle-workflows-modal = Toggle workflows modal
keybinding-desc-terminal-copy-git-branch = Copy git branch
keybinding-desc-terminal-clear-blocks = Clear Blocks
keybinding-desc-terminal-cursor-word-left = Move cursor one word to the left within an executing command
keybinding-desc-terminal-cursor-word-right = Move cursor one word to the right within an executing command
keybinding-desc-terminal-cursor-home = Move cursor home within an executing command
keybinding-desc-terminal-cursor-end = Move cursor end within an executing command
keybinding-desc-terminal-delete-word-left = Delete word left within an executing command
keybinding-desc-terminal-delete-line-start = Delete to line start within an executing command
keybinding-desc-terminal-delete-line-end = Delete to line end within an executing command
keybinding-desc-terminal-backward-tabulation = Backward tabulation within an executing command
keybinding-desc-terminal-select-previous-block = Select previous block
keybinding-desc-terminal-select-next-block = Select next block
keybinding-desc-terminal-share-selected-block = Share selected block
keybinding-desc-terminal-bookmark-selected-block = Bookmark selected block
keybinding-desc-terminal-find-within-selected-block = Find within selected block
keybinding-desc-terminal-copy-command-and-output = Copy command and output
keybinding-desc-terminal-copy-command-output = Copy command output
keybinding-desc-terminal-copy-command = Copy command
keybinding-desc-terminal-scroll-up-one-line = Scroll terminal output up one line
keybinding-desc-terminal-scroll-down-one-line = Scroll terminal output down one line
keybinding-desc-terminal-scroll-up-one-page = Scroll terminal output up one page
keybinding-desc-terminal-scroll-down-one-page = Scroll terminal output down one page
keybinding-desc-terminal-open-file-manager = Toggle this pane to the file manager (rooted at the pane's directory)
keybinding-desc-terminal-scroll-to-top-of-block = Scroll to top of selected block
keybinding-desc-terminal-scroll-to-bottom-of-block = Scroll to bottom of selected block
keybinding-desc-terminal-select-all-blocks = Select all blocks
keybinding-desc-terminal-expand-blocks-above = Expand selected blocks above
keybinding-desc-terminal-expand-blocks-below = Expand selected blocks below
keybinding-desc-terminal-insert-command-correction = Insert Command Correction
keybinding-desc-terminal-setup-guide = Setup Guide
keybinding-desc-terminal-onboarding-warp-input-terminal = [Debug] Onboarding Callout: WarpInput - Terminal
keybinding-desc-terminal-onboarding-warp-input-project = [Debug] Onboarding Callout: WarpInput - Project
keybinding-desc-terminal-onboarding-warp-input-no-project = [Debug] Onboarding Callout: WarpInput - No Project
keybinding-desc-terminal-onboarding-modality-project = [Debug] Onboarding Callout: Modality - Project
keybinding-desc-terminal-onboarding-modality-no-project = [Debug] Onboarding Callout: Modality - No Project
keybinding-desc-terminal-onboarding-modality-terminal = [Debug] Onboarding Callout: Modality - Terminal
keybinding-desc-terminal-import-external-settings = Import External Settings
keybinding-desc-terminal-share-current-session = Share current session
keybinding-desc-terminal-stop-sharing-current-session = Stop sharing current session
keybinding-desc-terminal-toggle-block-filter = Toggle block filter on selected or last block
keybinding-desc-terminal-toggle-sticky-command-header = Toggle Sticky Command Header in Active Pane
keybinding-desc-terminal-toggle-autoexecute-mode = Toggle Auto-execute Mode
keybinding-desc-terminal-toggle-queue-next-prompt = Toggle Queue Next Prompt

# Pane group bindings
keybinding-desc-pane-group-close-current-session = Close Current Session
keybinding-desc-pane-group-split-left = Split pane left
keybinding-desc-pane-group-split-up = Split pane up
keybinding-desc-pane-group-split-down = Split pane down
keybinding-desc-pane-group-split-right = Split pane right
keybinding-desc-pane-group-switch-left = Switch panes left
keybinding-desc-pane-group-switch-right = Switch panes right
keybinding-desc-pane-group-switch-up = Switch panes up
keybinding-desc-pane-group-switch-down = Switch panes down
keybinding-desc-pane-group-resize-left = Resize pane > Move divider left
keybinding-desc-pane-group-resize-right = Resize pane > Move divider right
keybinding-desc-pane-group-resize-up = Resize pane > Move divider up
keybinding-desc-pane-group-resize-down = Resize pane > Move divider down
keybinding-desc-pane-group-toggle-maximize = Toggle Maximize Active Pane

# Root view bindings
keybinding-desc-root-view-toggle-fullscreen = Toggle fullscreen
keybinding-desc-root-view-enter-onboarding-state = [Debug] Enter Onboarding State

# Workflow view bindings
keybinding-desc-workflow-view-save = Save workflow
keybinding-desc-workflow-view-close = Close

# Editor view binding desc (shared by editor/view/mod.rs, code/editor/view/actions.rs, notebooks/editor/view.rs)
keybinding-desc-editor-copy = Copy
keybinding-desc-editor-cut = Cut
keybinding-desc-editor-paste = Paste
keybinding-desc-editor-undo = Undo
keybinding-desc-editor-redo = Redo
keybinding-desc-editor-select-left-by-word = Select one word to the left
keybinding-desc-editor-select-right-by-word = Select one word to the right
keybinding-desc-editor-select-left = Select one character to the left
keybinding-desc-editor-select-right = Select one character to the right
keybinding-desc-editor-select-up = Select up
keybinding-desc-editor-select-down = Select down
keybinding-desc-editor-select-all = Select all
keybinding-desc-editor-select-to-line-start = Select to start of line
keybinding-desc-editor-select-to-line-end = Select to end of line
keybinding-desc-editor-select-to-line-start-cap = Select To Line Start
keybinding-desc-editor-select-to-line-end-cap = Select To Line End
keybinding-desc-editor-clear-and-copy-lines = Copy and clear selected lines
keybinding-desc-editor-add-next-occurrence = Add selection for next occurrence
keybinding-desc-editor-up = Move cursor up
keybinding-desc-editor-down = Move cursor down
keybinding-desc-editor-left = Move cursor left
keybinding-desc-editor-right = Move cursor right
keybinding-desc-editor-move-to-line-start = Move to start of line
keybinding-desc-editor-move-to-line-end = Move to end of line
keybinding-desc-editor-move-to-line-start-short = Move to line start
keybinding-desc-editor-move-to-line-end-short = Move to line end
keybinding-desc-editor-home = Home
keybinding-desc-editor-end = End
keybinding-desc-editor-cmd-down = Move cursor to the bottom
keybinding-desc-editor-cmd-up = Move cursor to the top
keybinding-desc-editor-move-to-and-select-buffer-start = Select and move to the top
keybinding-desc-editor-move-to-and-select-buffer-end = Select and move to the bottom
keybinding-desc-editor-move-forward-one-word = Move forward one word
keybinding-desc-editor-move-backward-one-word = Move backward one word
keybinding-desc-editor-move-forward-one-word-cap = Move Forward One Word
keybinding-desc-editor-move-backward-one-word-cap = Move Backward One Word
keybinding-desc-editor-move-to-paragraph-start = Move to the start of the paragraph
keybinding-desc-editor-move-to-paragraph-end = Move to the end of the paragraph
keybinding-desc-editor-move-to-paragraph-start-short = Move to start of paragraph
keybinding-desc-editor-move-to-paragraph-end-short = Move to end of paragraph
keybinding-desc-editor-move-to-buffer-start = Move to the start of the buffer
keybinding-desc-editor-move-to-buffer-end = Move to the end of the buffer
keybinding-desc-editor-cursor-at-buffer-start = Cursor at buffer start
keybinding-desc-editor-cursor-at-buffer-end = Cursor at buffer end
keybinding-desc-editor-backspace = Remove the previous character
keybinding-desc-editor-cut-word-left = Cut word left
keybinding-desc-editor-cut-word-right = Cut word right
keybinding-desc-editor-delete-word-left = Delete word left
keybinding-desc-editor-delete-word-right = Delete word right
keybinding-desc-editor-cut-all-left = Cut all left
keybinding-desc-editor-cut-all-right = Cut all right
keybinding-desc-editor-delete-all-left = Delete all left
keybinding-desc-editor-delete-all-right = Delete all right
keybinding-desc-editor-delete = Delete
keybinding-desc-editor-clear-lines = Clear selected lines
keybinding-desc-editor-insert-newline = Insert newline
keybinding-desc-editor-fold = Fold
keybinding-desc-editor-unfold = Unfold
keybinding-desc-editor-fold-selected-ranges = Fold selected ranges
keybinding-desc-editor-insert-last-word-prev-cmd = Insert last word of previous command
keybinding-desc-editor-move-backward-one-subword = Move Backward One Subword
keybinding-desc-editor-move-forward-one-subword = Move Forward One Subword
keybinding-desc-editor-select-left-by-subword = Select one subword to the left
keybinding-desc-editor-select-right-by-subword = Select one subword to the right
keybinding-desc-editor-accept-autosuggestion = Accept autosuggestion
keybinding-desc-editor-inspect-command = Inspect Command
keybinding-desc-editor-clear-buffer = Clear command editor
keybinding-desc-editor-add-cursor-above = Add cursor above
keybinding-desc-editor-add-cursor-below = Add cursor below
keybinding-desc-editor-insert-nonexpanding-space = Insert non-expanding space
keybinding-desc-editor-vim-exit-insert-mode = Exit Vim insert mode
keybinding-desc-editor-toggle-comment = Toggle comment
keybinding-desc-editor-go-to-line = Go to line
keybinding-desc-editor-find-in-code-editor = Find in code editor

# Code editor (Code) binding desc
keybinding-desc-code-save-as = Save file as
keybinding-desc-code-close-all-tabs = Close all tabs
keybinding-desc-code-close-saved-tabs = Close saved tabs

# Welcome view binding desc
keybinding-desc-welcome-terminal-session = Terminal session
keybinding-desc-welcome-add-repository = Add repository

# AI assistant panel binding desc
keybinding-desc-ai-assistant-close = Close Zaplex AI
keybinding-desc-ai-assistant-focus-terminal-input = Focus Terminal Input From Zaplex AI
keybinding-desc-ai-assistant-restart = Restart Zaplex AI

# Code review binding desc
keybinding-desc-code-review-save-all = Save all unsaved files in code review
keybinding-desc-code-review-show-find = Show find bar in code review

# Project buttons binding desc
keybinding-desc-project-buttons-open-repository = Open repository
keybinding-desc-project-buttons-create-new-project = Create new project

# Find view binding desc
keybinding-desc-find-next-occurrence = Find the next occurrence of your search query
keybinding-desc-find-prev-occurrence = Find the previous occurrence of your search query

# Notebook file / notebook binding desc
keybinding-desc-notebook-focus-terminal-input-from-file = Focus Terminal Input from File
keybinding-desc-notebook-reload-file = Reload file
keybinding-desc-notebook-increase-font-size = Increase notebook font size
keybinding-desc-notebook-decrease-font-size = Decrease notebook font size
keybinding-desc-notebook-reset-font-size = Reset notebook font size
keybinding-desc-notebook-focus-terminal-input = Focus Terminal Input from Notebook
keybinding-desc-notebook-fb-increase-font-size = Increase font size
keybinding-desc-notebook-fb-decrease-font-size = Decrease font size

# Notebook editor binding desc (extra to shared editor keys)
keybinding-desc-nbeditor-deselect-command = De-select shell commands
keybinding-desc-nbeditor-select-command = Select shell command at cursor
keybinding-desc-nbeditor-select-previous-command = Select previous command
keybinding-desc-nbeditor-select-next-command = Select next command
keybinding-desc-nbeditor-run-commands = Run selected commands
keybinding-desc-nbeditor-toggle-debug = Toggle rich-text debug mode
keybinding-desc-nbeditor-debug-copy-buffer = Copy rich-text buffer
keybinding-desc-nbeditor-debug-copy-selection = Copy rich-text selection
keybinding-desc-nbeditor-log-state = Log editor state
keybinding-desc-nbeditor-edit-link = Create or edit link
keybinding-desc-nbeditor-inline-code = Toggle inline code styling
keybinding-desc-nbeditor-strikethrough = Toggle strikethrough styling
keybinding-desc-nbeditor-underline = Toggle underline styling
keybinding-desc-nbeditor-find = Find in Notebook
keybinding-desc-nbeditor-next-find-match = Focus next match
keybinding-desc-nbeditor-previous-find-match = Focus previous match
keybinding-desc-nbeditor-toggle-regex-find = Toggle regular expression search
keybinding-desc-nbeditor-toggle-case-sensitive-find = Toggle case-sensitive search

# Pane group / undo close binding desc
keybinding-desc-get-started-terminal-session = Terminal session
keybinding-desc-undo-close-reopen-session = Reopen closed session
keybinding-desc-right-panel-toggle-maximize-code-review = Toggle Maximize Code Review Panel

# Workspace sync inputs binding desc
keybinding-desc-workspace-disable-sync-inputs = Stop Synchronizing Any Panes
keybinding-desc-workspace-toggle-sync-inputs-tab = Toggle Synchronizing All Panes in Current Tab
keybinding-desc-workspace-toggle-sync-inputs-all-tabs = Toggle Synchronizing All Panes in All Tabs

# Workspace a11y / debug binding desc
keybinding-desc-workspace-a11y-concise = [a11y] Set concise accessibility announcements
keybinding-desc-workspace-a11y-verbose = [a11y] Set verbose accessibility announcements
keybinding-desc-workspace-copy-access-token = Copy access token to clipboard

# Env var collection binding desc
keybinding-desc-env-var-collection-close = Close

# Auth / share modal binding desc
keybinding-desc-share-block-copy = Copy
keybinding-desc-auth-paste-token = Paste
keybinding-desc-conversation-details-copy = Copy

# Terminal extras binding desc
keybinding-desc-terminal-show-history = Show History
keybinding-desc-terminal-ask-ai-selection = Ask Zaplex AI about Selection
keybinding-desc-terminal-ask-ai-last-block = Ask Zaplex AI about last block
keybinding-desc-terminal-ask-ai = Ask Zaplex AI
keybinding-desc-terminal-load-agent-conversation = Load agent mode conversation (from debug link in clipboard)
keybinding-desc-terminal-toggle-session-recording = Toggle PTY Recording for Session

# Notebook editor extra
keybinding-desc-nbeditor-select-to-paragraph-start = Select to start of paragraph
keybinding-desc-nbeditor-select-to-paragraph-end = Select to end of paragraph

# Misc binding desc(收尾批次:常量/LazyLock/动态描述去硬编码)
keybinding-desc-save-file = Save file
keybinding-desc-new-agent-pane = New Agent Pane
keybinding-desc-edit-code-diff = Edit Code Diff
keybinding-desc-edit-requested-command = Edit requested command
keybinding-desc-set-input-mode-agent = Set Input Mode to Agent Mode
keybinding-desc-set-input-mode-terminal = Set Input Mode to Terminal Mode
keybinding-desc-toggle-hide-cli-responses = Toggle Hide CLI Responses
keybinding-desc-slash-command = Slash command: { $name }
keybinding-desc-take-control-of-running-command = Take control of running command

# --- Terminal zero-state block (welcome chips) ---
terminal-zero-state-title = New terminal session
terminal-zero-state-start-agent = start a new agent conversation
terminal-zero-state-cycle-history = cycle past commands and conversations
terminal-zero-state-open-code-review = open code review
terminal-zero-state-autodetect-prompts = autodetect agent prompts in terminal sessions
terminal-zero-state-dismiss = Don't show again

# --- Rules page (ai/facts/view/rule.rs) ---
rules-description = Rules enhance the agent by providing structured guidelines that help maintain consistency, enforce best practices, and adapt to specific workflows, including codebases or broader tasks.
rules-search-placeholder = Search rules
rules-name-placeholder = e.g. Rust rules
rules-description-placeholder = e.g. Never use unwrap in Rust
rules-zero-state-global = Once you add a rule, it will be shown here.
rules-zero-state-project = Once you generate a WARP.md rules file for a project, it will appear here.
rules-disabled-banner-prefix = Your rules are disabled and won't be used as context in sessions. You can {" "}
rules-disabled-banner-link = turn it back on
rules-disabled-banner-suffix = {" "}anytime.
rules-tab-global = Global
rules-tab-project = Project based
rules-add-button = Add
rules-init-project-button = Initialize Project

# --- Agent view zero-state + message bar ---
agent-zero-state-title = New agent conversation
agent-zero-state-description = Send a prompt below to start a new conversation
agent-zero-state-description-with-location = Send a prompt below to start a new conversation in `{ $location }`
agent-zero-state-recent-activity = RECENT ACTIVITY
agent-zero-state-hide-hints-tooltip = Hide shortcut hints (re-enable in Settings)
inline-agent-header-prompt-to-interact-command = Prompt agent to interact with `{ $command }`
inline-agent-header-prompt-to-interact-running-command = Prompt agent to interact with the running command
inline-agent-header-waiting-on-instructions = Agent is waiting for instructions
inline-agent-header-waiting-for-command = Agent is waiting for command to exit
inline-agent-header-agent-blocked = Agent needs your permission to continue
inline-agent-header-agent-in-control = Agent is in control
inline-agent-header-user-in-control = User is in control
agent-toolbar-edit-agent-toolbelt = Edit agent toolbelt
agent-toolbar-edit-cli-agent-toolbelt = Edit CLI agent toolbelt
agent-toolbar-available-chips = Available chips
agent-message-bar-get-figma-mcp = Get Figma MCP
agent-message-bar-enable-figma-mcp = Enable Figma MCP
agent-message-bar-enabling = Enabling...
child-agent-default-name = Agent
agent-zero-state-switch-model = switch model
agent-zero-state-go-back-to-terminal = go back to terminal
agent-message-bar-for-help = for help
agent-message-bar-for-commands = for commands
agent-message-bar-open-conversation = open conversation
agent-message-bar-for-code-review = for code review
agent-message-bar-resume-conversation = to resume conversation
agent-message-bar-hide-plan = to hide plan
agent-message-bar-view-plans = to view plans
agent-message-bar-view-plan = to view plan
agent-message-bar-fork-continue = to fork and continue
agent-message-bar-new-pane = {" "}new pane
agent-message-bar-new-tab = {" "}new tab
agent-message-bar-current-pane = {" "}current pane
agent-message-bar-hide-help = to hide help
agent-message-bar-autodetected-shell-command-prefix = autodetected shell command, {" "}
agent-message-bar-autodetected-shell-command = autodetected shell command
agent-message-bar-override = {" "}to override
agent-message-bar-exit-shell-mode = to exit shell mode
agent-message-bar-again-stop-exit = again to stop and exit
agent-message-bar-again-exit = again to exit
agent-message-bar-again-start-new-conversation = again to start new conversation
agent-shortcuts-input-shell-command = input shell command
agent-shortcuts-slash-commands = for slash commands
agent-shortcuts-file-paths-context = for file paths and attaching other context
agent-shortcuts-open-code-review = open code review
agent-shortcuts-toggle-conversation-list = toggle conversation list
agent-shortcuts-search-continue-conversations = search and continue conversations
agent-shortcuts-start-new-conversation = start a new conversation
agent-shortcuts-toggle-auto-accept = toggle auto-accept
agent-shortcuts-pause-agent = pause agent
agent-error-will-resume-when-network-restored = Will resume conversation when network connectivity is restored...
agent-error-attempting-resume-conversation = Attempting to resume conversation...

# --- ANCHOR-SUB-TOGGLE-PAIR (settings-toggle-pair) ---
toggle-setting-enable = Enable { $suffix }
toggle-setting-disable = Disable { $suffix }

toggle-suffix-active-ai = Active AI
toggle-suffix-ai-input-autodetect-agent = terminal command autodetection in agent input
toggle-suffix-ai-input-autodetect-nld = natural language detection
toggle-suffix-nld-in-terminal = agent prompt autodetection in terminal input
toggle-suffix-next-command = Next Command
toggle-suffix-prompt-suggestions = prompt suggestions
toggle-suffix-code-suggestions = code suggestions
toggle-suffix-nl-autosuggestions = natural language autosuggestions
toggle-suffix-voice-input = voice input
toggle-suffix-codebase-index = codebase index
toggle-suffix-auto-indexing = auto-indexing
toggle-suffix-compact-mode = compact mode
toggle-suffix-themes-sync-os = themes: sync with OS
toggle-suffix-cursor-blink = cursor blink
toggle-suffix-jump-bottom-block = jump to bottom of block button
toggle-suffix-block-dividers = block dividers
toggle-suffix-dim-inactive-panes = dim inactive panes
toggle-suffix-tab-indicators = tab indicators
toggle-suffix-focus-follows-mouse = focus follows mouse
toggle-suffix-zen-mode = zen mode
toggle-suffix-vertical-tabs = vertical tab layout
toggle-suffix-ligature-rendering = ligature rendering
toggle-suffix-copy-on-select = copy on select within the terminal
toggle-suffix-linux-selection-clipboard = linux selection clipboard
toggle-suffix-autocomplete-symbols = autocomplete quotes, parentheses, and brackets
toggle-suffix-restore-session = restore windows, tabs, and panes on startup
toggle-suffix-left-option-meta = Left Option key is Meta
toggle-suffix-left-alt-meta = Left Alt key is Meta
toggle-suffix-right-option-meta = Right Option key is Meta
toggle-suffix-right-alt-meta = Right Alt key is Meta
toggle-suffix-scroll-reporting = scroll reporting
toggle-suffix-completions-while-typing = completions while typing
toggle-suffix-command-corrections = command corrections
toggle-suffix-error-underlining = error underlining
toggle-suffix-syntax-highlighting = syntax highlighting
toggle-suffix-audible-bell = audible terminal bell
toggle-suffix-autosuggestions = autosuggestions
toggle-suffix-autosuggestion-keybinding-hint = autosuggestion keybinding hint
toggle-suffix-ssh-wrapper = Zaplex SSH wrapper
toggle-suffix-ssh-auto-discovery = suggest hosts from ~/.ssh/config when adding
toggle-suffix-link-tooltip = show tooltip on click on links
toggle-suffix-quit-warning = quit warning modal
toggle-suffix-alias-expansion = alias expansion
toggle-suffix-middle-click-paste = middle-click paste
toggle-suffix-code-as-default-editor = code as default editor
toggle-suffix-input-hint-text = input hint text
toggle-suffix-vim-keybindings = editing commands with Vim keybindings
toggle-suffix-vim-clipboard = Vim unnamed register as system clipboard
toggle-suffix-vim-status-bar = Vim status bar
toggle-suffix-focus-reporting = focus reporting
toggle-suffix-smart-select = smart select
toggle-suffix-input-message-line = terminal input message line
toggle-suffix-slash-commands-terminal = slash commands in terminal mode
toggle-suffix-integrated-gpu = integrated GPU rendering (low power)
toggle-suffix-wayland = Wayland for window management
toggle-suffix-app-analytics = local diagnostics
toggle-suffix-crash-reporting = crash reporting
toggle-suffix-secret-redaction = secret redaction
toggle-suffix-recording-mode = recording mode
toggle-suffix-inband-generators = in-band generators for new sessions
toggle-suffix-debug-network = debug network status
toggle-suffix-memory-stats = memory statistics

# Set agent thinking display
agent-thinking-display-show-collapse = Set agent thinking display: show & collapse
agent-thinking-display-always-show = Set agent thinking display: always show
agent-thinking-display-never-show = Set agent thinking display: never show

# --- ANCHOR-SUB-EXTERNAL-EDITOR (settings-external-editor) ---
settings-external-editor-choose-default = Choose an editor to open file links
settings-external-editor-choose-code-panels = Choose an editor to open files from the code review panel, project explorer, and global search
settings-external-editor-choose-layout = Choose a layout to open files in Zaplex
settings-external-editor-tabbed-header = Group files into single editor pane
settings-external-editor-tabbed-desc = When this setting is on, any files opened in the same tab will be automatically grouped into a single editor pane.
settings-external-editor-prefer-markdown = Open Markdown files in Zaplex's Markdown Viewer by default
settings-external-editor-layout-split-pane = Split Pane
settings-external-editor-layout-new-tab = New Tab
settings-external-editor-default-app = Default App

# =============================================================================
# SECTION: context-menu (Owner: agent-context-menu)
# 鼠标右键弹出菜单。surface 前缀:menu-{block,input,ai-block,tab,pane,filetree,codeeditor}-*
# =============================================================================

# --- block 右键菜单(terminal/view.rs) ---
menu-block-copy = Copy
menu-block-copy-url = Copy URL
menu-block-copy-path = Copy path
menu-block-show-in-finder = Show in Finder
menu-block-show-containing-folder = Show containing folder
menu-block-open-in-warp = Open in Zaplex
menu-block-open-in-editor = Open in editor
menu-block-insert-into-input = Insert into input
menu-block-copy-command = Copy command
menu-block-copy-commands = Copy commands
menu-block-find-within-block = Find within block
menu-block-find-within-blocks = Find within blocks
menu-block-scroll-to-top-of-block = Scroll to top of block
menu-block-scroll-to-top-of-blocks = Scroll to top of blocks
menu-block-scroll-to-bottom-of-block = Scroll to bottom of block
menu-block-scroll-to-bottom-of-blocks = Scroll to bottom of blocks
menu-block-save-as-workflow = Save as workflow
menu-block-ask-warp-ai = Ask Zaplex AI
menu-block-copy-output = Copy output
menu-block-copy-filtered-output = Copy filtered output
menu-block-toggle-block-filter = Toggle block filter
menu-block-toggle-bookmark = Toggle bookmark
menu-block-copy-prompt = Copy prompt
menu-block-copy-right-prompt = Copy right prompt
menu-block-copy-working-directory = Copy working directory
menu-block-copy-git-branch = Copy git branch
menu-block-edit-prompt = Edit prompt
menu-block-edit-cli-agent-toolbelt = Edit CLI agent toolbelt
menu-block-edit-agent-toolbelt = Edit agent toolbelt
menu-block-split-pane-right = Split pane right
menu-block-split-pane-left = Split pane left
menu-block-split-pane-down = Split pane down
menu-block-split-pane-up = Split pane up
menu-block-close-pane = Close pane

# --- input 右键菜单(terminal/view.rs) ---
menu-input-cut = Cut
menu-input-copy = Copy
menu-input-paste = Paste
menu-input-select-all = Select all
menu-input-command-search = Command search
menu-input-ai-command-search = AI command search
menu-input-ask-warp-ai = Ask Zaplex AI
menu-input-save-as-workflow = Save as workflow
menu-input-hide-hint-text = Hide input hint text
menu-input-show-hint-text = Show input hint text

# --- AI block overflow 菜单(terminal/view.rs) ---
menu-ai-block-copy = Copy
menu-ai-block-copy-prompt = Copy prompt
menu-ai-block-copy-output-as-markdown = Copy output as Markdown
menu-ai-block-copy-url = Copy URL
menu-ai-block-copy-path = Copy path
menu-ai-block-copy-command = Copy command
menu-ai-block-copy-git-branch = Copy git branch
menu-ai-block-save-as-prompt = Save as prompt
menu-ai-block-copy-conversation-text = Copy conversation text
menu-ai-block-fork-from-here = Fork from here
menu-ai-block-rewind-to-before-here = Rewind to before here
menu-ai-block-fork-from-last-query = Fork from last query
menu-ai-block-fork-from-query = Fork from "{ $query }"

# --- tab 右键菜单(tab.rs) ---
menu-tab-stop-sharing = Stop sharing
menu-tab-stop-sharing-all = Stop sharing all
menu-tab-copy-link = Copy link
menu-tab-rename = Rename tab
menu-tab-reset-name = Reset tab name
menu-tab-move-down = Move Tab Down
menu-tab-move-right = Move Tab Right
menu-tab-move-up = Move Tab Up
menu-tab-move-left = Move Tab Left
menu-tab-close = Close tab
menu-tab-close-other = Close other tabs
menu-tab-close-below = Close Tabs Below
menu-tab-close-right = Close Tabs to the Right
menu-tab-save-as-new-config = Save as new config
menu-tab-default-no-color = Default (no color)

# --- pane header 溢出菜单(terminal/view/pane_impl.rs) ---
menu-pane-copy-link = Copy link
menu-pane-stop-sharing-session = Stop session broadcast
menu-pane-open-on-desktop = Open on Desktop

# --- 文件树右键菜单(code/file_tree/view.rs) ---
menu-filetree-open-in-new-pane = Open in new pane
menu-filetree-open-in-new-tab = Open in new tab
menu-filetree-open-file = Open file
menu-filetree-new-file = New file
menu-filetree-cd-to-directory = cd to directory
menu-filetree-reveal-finder = Reveal in Finder
menu-filetree-reveal-explorer = Reveal in Explorer
menu-filetree-reveal-file-manager = Reveal in file manager
menu-filetree-rename = Rename
menu-filetree-delete = Delete
menu-filetree-attach-as-context = Attach as context
menu-filetree-copy-path = Copy path
menu-filetree-copy-relative-path = Copy relative path

# --- 代码编辑器右键菜单(code/local_code_editor.rs) ---
menu-codeeditor-go-to-definition = Go to definition
menu-codeeditor-find-references = Find references

# --- 共享标签:附加为 agent 上下文(blocklist/view_util.rs) ---
menu-attach-as-agent-context = Attach as agent context

# --- ANCHOR-SUB-SLASH-COMMANDS (agent-slash-commands) ---
# Slash command palette descriptions and argument hints
# (app/src/search/slash_command_menu/static_commands/commands.rs)
slash-cmd-agent-desc = Start a new conversation
slash-cmd-add-mcp-desc = Add new MCP server
slash-cmd-pr-comments-desc = Pull GitHub PR review comments
slash-cmd-create-environment-desc = Create an agent environment (Docker image + repos) via guided setup
slash-cmd-create-environment-hint = <optional repo paths or GitHub URLs>
slash-cmd-docker-sandbox-desc = Create a new docker sandbox terminal session
slash-cmd-create-new-project-desc = Have the agent walk you through creating a new coding project
slash-cmd-create-new-project-hint = <describe what you want to build>
slash-cmd-open-skill-desc = Open a skill's markdown file in Zaplex's built-in editor
slash-cmd-skills-desc = Invoke a skill
slash-cmd-add-prompt-desc = Add new Agent prompt
slash-cmd-add-rule-desc = Add a new global rule for the agent
slash-cmd-open-file-desc = Open a file in Zaplex's code editor
slash-cmd-open-file-hint = <path/to/file[:line[:col]]> or "@" to search
slash-cmd-rename-tab-desc = Rename the current tab
slash-cmd-rename-tab-hint = <tab name>
slash-cmd-fork-desc = Fork the current conversation in a new pane or a new tab
slash-cmd-fork-hint = <optional prompt to send in forked conversation>
slash-cmd-open-code-review-desc = Open code review
slash-cmd-init-desc = Generate or update an AGENTS.md file
agent-zero-state-init-callout = creates or updates this project's AGENTS.md
slash-cmd-open-project-rules-desc = Open the project rules file (AGENTS.md)
slash-cmd-open-mcp-servers-desc = Open MCP servers
slash-cmd-open-settings-file-desc = Open settings file (TOML)
slash-cmd-changelog-desc = Open the latest changelog
slash-cmd-open-repo-desc = Switch to another indexed repository
slash-cmd-open-rules-desc = View all of your global and project rules
slash-cmd-new-desc = Start a new conversation (alias for /agent)
slash-cmd-model-desc = Switch the base agent model
slash-cmd-profile-desc = Switch the active execution profile
slash-cmd-plan-desc = Prompt the agent to do some research and create a plan for a task
slash-cmd-plan-hint = <describe your task>
slash-cmd-compact-desc = Free up context by summarizing convo history
slash-cmd-compact-hint = <optional custom summarization instructions>
slash-cmd-compact-and-desc = Compact conversation and then send a follow-up prompt
slash-cmd-compact-and-hint = <prompt to send after compaction>
slash-cmd-queue-desc = Queue a prompt to send after the agent finishes responding
slash-cmd-queue-hint = <prompt to send when agent is done>
slash-cmd-fork-and-compact-desc = Fork current conversation and compact it in the forked copy
slash-cmd-fork-and-compact-hint = <optional prompt to send after compaction>
slash-cmd-fork-from-desc = Fork conversation from a specific query
slash-cmd-remote-control-desc = Start remote control for this session
slash-cmd-conversations-desc = Open conversation history
slash-cmd-prompts-desc = Search saved prompts
slash-cmd-rewind-desc = Rewind to a previous point in the conversation
slash-cmd-export-to-clipboard-desc = Export current conversation to clipboard in markdown format
slash-cmd-export-to-file-desc = Export current conversation to a markdown file
slash-cmd-export-to-file-hint = <optional filename>

# --- ANCHOR-SUB-PROMPT-TIPS ---
# Prompt editor modal (app/src/prompt/editor_modal.rs)
prompt-editor-title = Edit prompt
prompt-editor-warp-prompt-section = Zaplex terminal prompt
prompt-editor-shell-prompt-section = Shell prompt (PS1)
prompt-editor-restore-default = Restore default
prompt-editor-same-line-prompt = Same line prompt
prompt-editor-separator = Separator
prompt-editor-cancel = Cancel
prompt-editor-save-changes = Save changes

# Welcome tips (app/src/tips/tip_view.rs)
welcome-tips-command-palette-title = Command Palette
welcome-tips-command-palette-description = Easily discover everything you can do in Zaplex without your hands leaving the keyboard.
welcome-tips-split-pane-title = Split Pane
welcome-tips-split-pane-description = Split tabs into multiple panes to make your ideal layout.
welcome-tips-history-search-title = History Search
welcome-tips-history-search-description = Find, edit and re-run previously executed commands.
welcome-tips-ai-command-search-title = AI Command Search
welcome-tips-ai-command-search-description = Generate shell commands with natural language.
welcome-tips-theme-picker-title = Theme Picker
welcome-tips-theme-picker-description = Make Zaplex your own by choosing a built-in theme. Or create your own.
welcome-tips-shortcut-label = Shortcut
welcome-tips-skip = Skip Welcome Tips
welcome-tips-complete-title = Complete!
welcome-tips-complete-description = Nice work on finishing the welcome tips!
welcome-tips-close = Close Welcome Tips

# --- ANCHOR-SUB-SMALL-DIALOGS ---
# Rewind confirmation dialog (app/src/workspace/rewind_confirmation_dialog.rs)
rewind-dialog-title = Rewind
rewind-dialog-body = Are you sure you want to rewind? This will restore your code and conversation to before this point, and cancel any commands the agent is currently running. A copy of the original conversation will be saved in your conversation history.
rewind-dialog-info = Rewinding does not affect files edited manually or via shell commands.
rewind-dialog-cancel = Cancel
rewind-dialog-confirm = Rewind

# --- ANCHOR-SUB-SEARCH-PALETTES ---
# Search palettes (app/src/search/command_palette/view.rs, app/src/search/welcome_palette/view.rs)
command-palette-search-placeholder = Search for a command
command-palette-no-results = No results found
command-palette-toast-cannot-switch-conversations = Cannot switch conversations while agent is monitoring a command.
command-palette-toast-cannot-start-new-conversation = Cannot start a new conversation while agent is monitoring a command.
command-palette-zero-state-recent = Recent
command-palette-zero-state-suggested = Suggested
welcome-palette-search-placeholder = Code, build, or search for anything...
welcome-palette-no-results = No results found
search-filter-placeholder-history = Search history
search-filter-placeholder-workflows = Search workflows
search-filter-placeholder-agent-mode-workflows = Search prompts
search-filter-placeholder-notebooks = Search notebooks
search-filter-placeholder-plans = Search plans
search-filter-placeholder-natural-language = e.g. replace string in file
search-filter-placeholder-actions = Search actions
search-filter-placeholder-sessions = Search sessions
search-filter-placeholder-conversations = Search conversations
search-filter-placeholder-historical-conversations = Search historical conversations
search-filter-placeholder-launch-configurations = Search launch configurations
search-filter-placeholder-drive = Search objects in drive
search-filter-placeholder-environment-variables = Search environment variables
search-filter-placeholder-prompt-history = Search prompt history
search-filter-placeholder-files = Search files
search-filter-placeholder-commands = Search commands
search-filter-placeholder-blocks = Search blocks
search-filter-placeholder-code = Search code symbols
search-filter-placeholder-rules = Search AI rules
search-filter-placeholder-repos = Search code repos
search-filter-placeholder-diff-sets = Search diff sets
search-filter-placeholder-static-slash-commands = Search static slash commands
search-filter-placeholder-skills = Search skills
search-filter-placeholder-base-models = Search base models
search-filter-placeholder-full-terminal-use-models = Search full terminal use models
search-filter-placeholder-current-directory-conversations = Search conversations in current directory
search-filter-display-history = history
search-filter-display-workflows = workflows
search-filter-display-agent-mode-workflows = prompts
search-filter-display-notebooks = notebooks
search-filter-display-plans = plans
search-filter-display-natural-language = AI command suggestions
search-filter-display-actions = actions
search-filter-display-sessions = sessions
search-filter-display-conversations = conversations
search-filter-display-launch-configurations = launch configurations
search-filter-display-drive = Zaplex Drive
search-filter-display-environment-variables = environment variables
search-filter-display-prompt-history = prompt history
search-filter-display-files = files
search-filter-display-commands = commands
search-filter-display-blocks = blocks
search-filter-display-code = code
search-filter-display-rules = rules
search-filter-display-repos = repos
search-filter-display-diff-sets = diff sets
search-filter-display-static-slash-commands = slash commands
search-filter-display-historical-conversations = historical conversations
search-filter-display-skills = skills
search-filter-display-base-models = base models
search-filter-display-full-terminal-use-models = full terminal use models
search-filter-display-current-directory-conversations = current directory conversations
search-results-menu-no-results = No results found
search-results-menu-prompts-title = Prompts
ai-context-diffset-uncommitted-changes = Uncommitted changes
ai-context-diffset-changes-vs-main-branch = Changes vs. main branch
ai-context-diffset-changes-vs-branch = Changes vs. { $branch }
ai-context-diffset-uncommitted-changes-description = All uncommitted changes in the working directory
ai-context-diffset-changes-vs-main-branch-description = All changes compared to the main branch
ai-context-diffset-changes-vs-branch-description = All changes compared to { $branch }
ai-context-code-search-failed = Code search failed
ai-context-files-directory-accessibility-label = Directory: { $path }
ai-context-files-file-accessibility-label = File: { $path }
ai-context-blocks-just-now = Just now
ai-context-blocks-minutes-ago = { $count ->
        [one] 1 minute ago
       *[other] { $count } minutes ago
    }
ai-context-blocks-hours-ago = { $count ->
        [one] 1 hour ago
       *[other] { $count } hours ago
    }
ai-context-blocks-days-ago = { $count ->
        [one] 1 day ago
       *[other] { $count } days ago
    }
time-format-just-now = just now
time-format-just-now-sentence-case = Just now
time-format-minutes-ago = { $count } min ago
time-format-hours-ago = { $count ->
        [one] 1 hour ago
       *[other] { $count } hours ago
    }
time-format-days-ago = { $count ->
        [one] 1 day ago
       *[other] { $count } days ago
    }
time-format-weeks-ago = { $count ->
        [one] 1 week ago
       *[other] { $count } weeks ago
    }
time-format-months-ago = { $count ->
        [one] 1 month ago
       *[other] { $count } months ago
    }
time-format-years-ago = { $count ->
        [one] 1 year ago
       *[other] { $count } years ago
    }
ai-context-blocks-no-output = No output
ai-context-blocks-accessibility-label = Block: { $command }

# --- ANCHOR-SUB-DRIVE-NAMING-IMPORT ---
# Drive naming dialog (app/src/drive/cloud_object_naming_dialog.rs)
drive-naming-notebook-name = Notebook name
drive-naming-folder-name = Folder name
drive-naming-collection-name = Collection name
drive-naming-create = Create
drive-naming-cancel = Cancel
drive-naming-rename = Rename

# Drive import modal (app/src/drive/import/modal.rs, app/src/drive/import/modal_body.rs)
drive-import-title = Import
drive-import-close = Close
drive-import-cancel = Cancel
drive-import-preparing = Preparing...
drive-import-choose-files = Choose files...
drive-import-learn-file-support = Learn about file support and formatting
drive-import-file-upload-error = Failed to upload file to server
drive-import-folder-upload-error = Failed to upload folder to server

# Drive main panel and workflow editor (app/src/drive/index.rs, app/src/drive/workflows/*)
drive-title = Drive
drive-environment-variables = Environment variables
drive-folder = Folder
drive-notebook = Notebook
drive-workflow = Workflow
drive-prompt = Prompt
drive-import = Import
drive-remove = Remove
drive-new-folder = New folder
drive-new-notebook = New notebook
drive-new-workflow = New workflow
drive-new-prompt = New prompt
drive-new-environment-variables = New environment variables
drive-offline-banner = You are offline. Some files will be read only.
drive-sort-by = Sort by
drive-retry-sync = Retry sync
drive-empty-trash = Empty trash
drive-trash-section-title = TRASH
drive-trash-title = Trash
drive-trash-deletion-warning = Items in the trash will be deleted forever after 30 days.
drive-team-space-zero-state = Team spaces are unavailable in local builds. Manage workflows and notebooks in Personal.
drive-sign-up-storage-limit = Local storage limits are enforced on this device.
drive-local-storage-limit-description = Local storage limits are enforced on this device. Remove unused items to create space for new Zaplex Drive objects.
drive-sign-up = Manage locally
drive-copy-link = Copy link
drive-collapse-all = Collapse all
drive-revert-to-server = Revert to server
drive-attach-to-active-session = Attach to active session
drive-copy-prompt = Copy prompt
drive-copy-workflow-text = Copy workflow text
drive-copy-id = Copy id
drive-copy-variables = Copy variables
drive-load-in-subshell = Load in subshell
drive-delete-forever = Delete forever
drive-rename = Rename
drive-retry = Retry
drive-move-to-space = Move to { $space }
drive-open-on-desktop = Open on Desktop
drive-duplicate = Duplicate
drive-export = Export
drive-trash-menu = Trash
drive-open = Open
drive-edit = Edit
drive-restore = Restore
drive-compare-plans = Compare plans
drive-manage-billing = Manage billing
drive-object-type-notebook-plural = notebook
drive-object-type-workflow-plural = workflow
drive-object-type-folder-plural = folder
drive-object-type-env-var-collection-plural = environment variable collection
drive-object-type-object-plural = object
drive-object-type-notebooks = Notebooks
drive-object-type-workflows = Workflows
drive-object-type-environment-variables = Environment Variables
drive-object-type-folders = Folders
drive-object-type-agent-workflows = Agent Workflows
drive-object-type-ai-fact = AI Fact
drive-object-type-rules = Rules
drive-object-type-mcp-server = MCP Server
drive-object-type-mcp-servers = MCP Servers
drive-shared-object-limit-hit-banner-prefix = You've reached the local { $object_type } limit.
drive-shared-object-limit-hit-banner = You've reached the local { $object_type } limit.
drive-payment-issue-banner-prefix = Shared objects have been restricted due to a subscription payment issue.
drive-payment-issue-banner-admin = Shared objects have been restricted due to a subscription payment issue. Please update your payment information to restore access.
drive-payment-issue-banner-admin-enterprise = Shared objects have been restricted due to a subscription payment issue. Please contact support@warp.dev to restore access.
drive-payment-issue-banner-nonadmin = Shared objects have been restricted due to a subscription payment issue. Please contact a team admin to restore access.
drive-empty-trash-title = Are you sure you want to empty the trash?
drive-empty-trash-body = This action cannot be undone.
drive-empty-trash-confirm = Yes, empty trash
drive-empty-trash-cancel = Cancel
workflow-title-placeholder = Untitled workflow
workflow-description-placeholder = Add a description
workflow-title-input-placeholder = Add a title
workflow-description-input-placeholder = Add a description
workflow-new-argument = New argument
workflow-arguments-label = Arguments
workflow-argument-description-placeholder = Description
workflow-argument-value-placeholder = Value (optional)
workflow-default-value-placeholder = Default value (optional)
workflow-agent-mode-query-placeholder = Enter your prompt here... (e.g., 'Create a function to sort an array of objects by date' or 'Help me debug this React component').
workflow-save = Save workflow
workflow-unsaved-changes = You have unsaved changes.
workflow-keep-editing = Keep editing
workflow-discard-changes = Discard changes
workflow-tooltip-restore-from-trash = Restore workflow from trash
workflow-enum-new = New
workflow-alias-name-placeholder = alias name
workflow-add-argument-tooltip = Add a workflow argument

# Workspace panels (app/src/workspace/view/*)
workspace-conversation-list-search = Search
workspace-conversation-list-active = ACTIVE
workspace-conversation-list-past = PAST
workspace-conversation-list-view-all = View all
workspace-conversation-list-show-less = Show less
workspace-conversation-list-empty-title = No conversations yet
workspace-conversation-list-empty-description = Your active and past agent conversations will appear here.
workspace-conversation-list-new-conversation = New conversation
conversation-untitled = Untitled conversation
conversation-deleted = Deleted conversation
conversation-delete-title = Delete “{ $title }”?
conversation-delete-title-untitled = Delete conversation?
conversation-delete-body = This conversation will be permanently deleted. This can’t be undone.
workspace-conversation-list-no-matching = No matching conversations
workspace-conversation-list-delete = Delete
workspace-conversation-list-delete-in-progress-error = Conversations cannot be deleted while in progress.
workspace-conversation-list-fork-new-pane = Fork in new pane
workspace-conversation-list-fork-new-tab = Fork in new tab
workspace-conversation-list-fallback-title = Conversation
command-palette-conversations-active-pane = Active pane conversations
command-palette-conversations-other-active = Other active conversations
command-palette-conversations-past = Past conversations
command-palette-conversations-fork-current = Fork current conversation
command-palette-conversations-fork-current-with-title = Fork current conversation ({ $title })
command-palette-conversations-a11y-navigate = Press enter to navigate to conversation
command-palette-conversations-a11y-fork = Press enter to fork the current conversation into a new conversation.
command-palette-conversations-a11y-new = Press enter to create a new conversation.
workspace-left-panel-project-explorer = Project explorer
project-explorer-empty-description = No project found in this session. Open a session in a project directory to browse its files.
project-explorer-empty-title = No project found
project-explorer-unavailable-title = Project explorer unavailable
project-explorer-unavailable-disabled-description = The Project Explorer requires access to your local workspace. Open a new session or navigate to an active session to view.
project-explorer-unavailable-remote-description = The Project Explorer requires access to your local workspace, which isn’t supported in remote sessions.
project-explorer-unavailable-wsl-description = The Project Explorer doesn't currently work in WSL.
workspace-left-panel-global-search = Global search
workspace-left-panel-warp-drive = Zaplex Drive
workspace-left-panel-agent-conversations = Agent conversations
workspace-left-panel-ssh-manager = Connections
workspace-left-panel-server-file-browser = Server files
workspace-left-panel-skill-manager = Skill Manager
workspace-left-panel-cockpit = AI sessions
workspace-left-panel-cockpit-accounts = AI accounts
workspace-left-panel-cockpit-waiting = { $count ->
    [one] AI sessions: { $count } agent needs you
   *[other] AI sessions: { $count } agents need you
}
cockpit-sessions-waiting-toast = Waiting on you: { $sessions }
cockpit-attention-inbox-title = Open items
cockpit-attention-inbox-count = { $count ->
    [0] Nothing is waiting on you
    [one] { $count } agent is waiting on you
   *[other] { $count } agents are waiting on you
}
cockpit-attention-inbox-empty = All clear — nothing is waiting on you.
cockpit-attention-pulse-tooltip = { $count ->
    [one] { $count } agent needs you – click to open it
   *[other] { $count } agents need you – click to open the next
}
cockpit-attention-nothing-waiting = Nothing needs you right now.
cockpit-open-dashboard-tooltip = Open cockpit dashboard
cockpit-pane-title = Cockpit
cockpit-pane-col-today = Today
cockpit-pane-col-5h = 5h block
cockpit-pane-col-week = Week
cockpit-pane-provenance-legend = ~ = transcript estimate · API list prices verified { $date } · unmarked = live subscription usage
cockpit-session-adopt = ▸ adopt
cockpit-session-transcript = log
cockpit-transcript-title = { $provider } transcript
cockpit-transcript-missing = No transcript history is available for this session.
cockpit-transcript-empty = The transcript exists but contains no conversation turns.
cockpit-transcript-unsupported = This transcript format is not supported by this Zaplex version.
cockpit-transcript-malformed = The transcript is malformed and cannot be displayed safely.
cockpit-transcript-too-large = The transcript exceeds the safe display limits.
cockpit-transcript-unavailable = The transcript is currently unavailable. Please try again.
cockpit-transcript-truncated = Older or oversized content was omitted at the safe display limits.
cockpit-transcript-open-error = The transcript could not be opened safely. Please try again.
cockpit-remote-transcript-open-error = The remote transcript could not be loaded safely. Please try again.
cockpit-session-fork = fork
cockpit-session-fork-worktree = +worktree
# Cockpit sidebar runtime strings (WS2: were hard-coded English format! literals)
cockpit-card-cost-line = today { $cost } · { $tokens }
cockpit-card-sessions-active = ● { $count } active
cockpit-card-sessions-waiting = ● { $count } waiting
cockpit-card-sessions-running = ◌ { $count } running
cockpit-card-sessions-count = { $count } { $count ->
    [one] running session
   *[other] running sessions
}
cockpit-card-reset-5h = 5h ↻ { $reset }
cockpit-card-reset-week = wk ↻ { $reset }
cockpit-card-reset-both = 5h ↻ { $reset5h } · wk ↻ { $resetwk }
cockpit-conductor-needs-me-badge = ● { $count }
cockpit-header-cost-summary = today { $today } · { $week } wk
cockpit-header-all-accounts = All accounts
cockpit-header-all-accounts-tooltip = Open the overview of all accounts with their costs as an additional pane
# List-price cost estimates. Fluent does not localize decimal separators, so the
# whole dollars and the cents are placed separately.
cockpit-cost-estimate = ~${ $whole }.{ $cents }
cockpit-cost-unpriced = unpriced
cockpit-cost-partly-unpriced = partly unpriced
cockpit-cost-unpriced-models = No list price: { $models }
cockpit-cost-unknown-model = unknown model
cockpit-cost-source = Costs: estimate from API list prices as of { $date }
cockpit-fleet-cost-summary = today { $today } · 5h { $block } · wk { $week }
cockpit-fleet-accounts = { $count ->
    [one] { $count } account
   *[other] { $count } accounts
}
cockpit-fleet-working = ▶ { $count } working
cockpit-fleet-waiting = { $count } { $count ->
    [one] waiting on you
   *[other] waiting on you
}
cockpit-fleet-more-sessions = … { $count } more
# Review cluster. "reviewed" is deliberately not "approved": the mark is a
# private note to yourself — it tells the agent nothing and approves nothing.
cockpit-session-review = Review
cockpit-session-mark-reviewed = ✓ Mark reviewed
cockpit-session-is-reviewed = ✓ Reviewed
cockpit-session-redirect = ↻ Redirect
cockpit-session-compact = ⚙ /compact
cockpit-session-clear = ⌫ /clear
cockpit-session-live-unavailable = “{ $session }” is running on { $host }. Zaplex cannot currently open its agent terminal. Use the terminal where you started this session. The session keeps running unchanged.
cockpit-session-no-longer-available = This session is no longer available on { $host }. Nothing was started.
workspace-left-panel-cockpit-empty = No Claude or Codex accounts found.
cockpit-loading = Loading accounts…
cockpit-scan-failed = Some accounts could not be read.
cockpit-retry = Try again
cockpit-disabled = The cockpit is turned off.
skill-manager-search-placeholder = Search skills
skill-manager-filter-all = All
skill-manager-filter-provider = Source
skill-manager-meta-default = Default
skill-manager-meta-duplicate = Duplicate
skill-manager-empty = No skills match the current filters.
skill-manager-preview-empty = Select a skill to preview SKILL.md.
workspace-left-panel-ssh-manager-placeholder = SSH Manager — coming soon
workspace-left-panel-ssh-manager-detail-empty = Select a server to see its details.
workspace-left-panel-ssh-manager-detail-host = Host
workspace-left-panel-ssh-manager-detail-port = Port
workspace-left-panel-ssh-manager-detail-user = User
workspace-left-panel-ssh-manager-detail-auth = Auth
workspace-left-panel-ssh-manager-detail-key-path = Key path
workspace-left-panel-ssh-manager-auth-password = Password
workspace-left-panel-ssh-manager-auth-key = Private key
workspace-left-panel-ssh-manager-auth-onekey = OneKey
workspace-left-panel-ssh-manager-detail-resilience = Session persistence
workspace-left-panel-ssh-manager-resilience-off = Standard
workspace-left-panel-ssh-manager-resilience-on = Persistent
workspace-left-panel-ssh-manager-detail-ring-ceiling = Scrollback buffer
workspace-left-panel-ssh-manager-diagnostics-title = Runtime diagnostics
workspace-left-panel-ssh-manager-diagnostics-refresh = Refresh
workspace-left-panel-ssh-manager-diagnostics-loading = Loading measured runtime diagnostics…
workspace-left-panel-ssh-manager-diagnostics-refreshing = Refreshing; retained measurements are marked stale.
workspace-left-panel-ssh-manager-diagnostics-retained-stale = Refresh failed; retained measurements are stale.
workspace-left-panel-ssh-manager-diagnostics-available = Available
workspace-left-panel-ssh-manager-diagnostics-unavailable = Unavailable
workspace-left-panel-ssh-manager-diagnostics-unsupported = Unsupported
workspace-left-panel-ssh-manager-diagnostics-stale = Measurement stale
workspace-left-panel-ssh-manager-diagnostics-not-configured = Not configured
workspace-left-panel-ssh-manager-diagnostics-auth-unavailable = Runtime diagnostics are unavailable because the saved authentication cannot be resolved.
workspace-left-panel-ssh-manager-diagnostics-needs-key = Runtime diagnostics require key-based authentication.
workspace-left-panel-ssh-manager-diagnostics-platform-unavailable = Runtime diagnostics are unavailable on this platform.
workspace-left-panel-ssh-manager-diagnostics-runtime-identity = { $version } · { $runtime }
workspace-left-panel-ssh-manager-diagnostics-output-cap = Output-ring capacity
workspace-left-panel-ssh-manager-diagnostics-host-available = Host available memory
workspace-left-panel-ssh-manager-diagnostics-memory-floor = Daemon minimum available memory
workspace-left-panel-ssh-manager-diagnostics-memavailable = MemAvailable · Linux
workspace-left-panel-ssh-manager-diagnostics-pss = Proportional set size (PSS) · Linux
workspace-left-panel-ssh-manager-diagnostics-session = Session { $id }
workspace-left-panel-ssh-manager-diagnostics-session-output = { $session } · output-ring usage
workspace-left-panel-ssh-manager-diagnostics-session-process = { $session } · process memory
workspace-left-panel-ssh-manager-onekey-credential = Credential
workspace-left-panel-ssh-manager-onekey-new = New credential
workspace-left-panel-ssh-manager-onekey-label = Credential name
workspace-left-panel-ssh-manager-onekey-user = Credential user
workspace-left-panel-ssh-manager-onekey-password = Credential password
workspace-left-panel-ssh-manager-onekey-password-required = New OneKey credentials require a password.
workspace-left-panel-ssh-manager-onekey-save-before-connect = Save the OneKey credential before connecting.
workspace-left-panel-ssh-manager-onekey-select = Select credential
workspace-left-panel-ssh-manager-onekey-select-required = Select a OneKey credential.
workspace-left-panel-ssh-manager-onekey-manage = Manage OneKey
workspace-left-panel-ssh-manager-onekey-manager-title = OneKey Manager
workspace-left-panel-ssh-manager-onekey-manager-subtitle = Reuse one credential across SSH hosts.
workspace-left-panel-ssh-manager-onekey-add = Add
workspace-left-panel-ssh-manager-onekey-delete = Delete
workspace-left-panel-ssh-manager-onekey-type = Type
workspace-left-panel-ssh-manager-onekey-type-password = Password
workspace-left-panel-ssh-manager-onekey-type-key = Private key
workspace-left-panel-ssh-manager-onekey-key-path = Key path
workspace-left-panel-ssh-manager-onekey-key-path-required = Key path is required for private key credentials.
workspace-left-panel-ssh-manager-onekey-secret = Password
workspace-left-panel-ssh-manager-onekey-save = Save
workspace-left-panel-ssh-manager-onekey-label-required = Credential name cannot be empty.
workspace-left-panel-ssh-manager-onekey-unsaved-changes = Save, discard, or cancel before leaving these changes.
workspace-left-panel-ssh-manager-delete-title = Delete “{ $name }”?
workspace-left-panel-ssh-manager-delete-host-summary = This permanently deletes this saved host and its stored host credentials.
workspace-left-panel-ssh-manager-delete-folder-empty = This permanently deletes this empty folder.
workspace-left-panel-ssh-manager-delete-folder-summary =
    { $count ->
        [one] This permanently deletes this folder, the saved host it contains, and that host’s stored credentials.
       *[other] This permanently deletes this folder, all { $count } saved hosts it contains, and their stored credentials.
    }
workspace-left-panel-ssh-manager-delete-contained-hosts = Contained hosts: { $hosts }
workspace-left-panel-ssh-manager-delete-credential-assignments-none = Stored credentials affected: none.
workspace-left-panel-ssh-manager-delete-credential-assignments = Stored credentials affected: { $assignments }.
workspace-left-panel-ssh-manager-delete-credential-password = stored password (removed)
workspace-left-panel-ssh-manager-delete-credential-passphrase = stored key passphrase (removed)
workspace-left-panel-ssh-manager-delete-credential-root-password = stored root password (removed)
workspace-left-panel-ssh-manager-delete-credential-identity-file = identity file reference “{ $path }” (file remains on disk)
workspace-left-panel-ssh-manager-delete-credential-onekey-assignment = OneKey assignment “{ $label }” (shared credential remains available)
workspace-left-panel-ssh-manager-delete-credential-unavailable = unavailable credential
workspace-left-panel-ssh-manager-delete-cannot-undo = This action cannot be undone.
workspace-left-panel-ssh-manager-menu-new-folder = New folder
workspace-left-panel-ssh-manager-menu-new-server = New SSH server
workspace-left-panel-ssh-manager-default-folder-name = New folder
workspace-left-panel-ssh-manager-default-server-name = New server
workspace-left-panel-ssh-manager-clone-name-suffix = (copy)
workspace-left-panel-ssh-manager-note-imported-from = Imported from
workspace-left-panel-ssh-manager-note-discovered-via-tailscale = Discovered via Tailscale
workspace-left-panel-ssh-manager-menu-edit = Edit
workspace-left-panel-ssh-manager-menu-connect = Connect
workspace-left-panel-ssh-manager-menu-sessions = Zaplex sessions
workspace-left-panel-ssh-manager-menu-refresh-sessions = Refresh Zaplex sessions
menu-pane-open-file-manager = Open file manager here
sftp-context-menu-open = Open
sftp-context-menu-download = Download
sftp-context-menu-rename = Rename
sftp-context-menu-delete = Delete
sftp-context-menu-details = Details
workspace-left-panel-ssh-manager-menu-sftp = File Manager
workspace-left-panel-ssh-manager-connecting = connecting…
workspace-left-panel-ssh-manager-zaplex-sessions = Zaplex sessions
workspace-left-panel-ssh-manager-sessions-loading = Loading sessions…
workspace-left-panel-ssh-manager-sessions-empty = No Zaplex sessions
workspace-left-panel-ssh-manager-sessions-not-persistent = Set "Session persistence" to Persistent to use this
workspace-left-panel-ssh-manager-sessions-unix-only = Daemon sessions are only supported on Unix hosts.
workspace-left-panel-ssh-manager-sessions-needs-key = Zaplex sessions require an SSH key. Configure key authentication in the host settings.
workspace-left-panel-ssh-manager-session-id = Session ID: { $id }
workspace-left-panel-ssh-manager-session-open-here = Open in this window
workspace-left-panel-ssh-manager-session-show-tab = Show tab
workspace-left-panel-ssh-manager-session-metadata = { $command } · { $opened }
workspace-left-panel-ssh-manager-session-last-opened-now = last opened just now
workspace-left-panel-ssh-manager-session-last-opened-minutes = { $count ->
        [one] last opened 1 minute ago
       *[other] last opened { $count } minutes ago
    }
workspace-left-panel-ssh-manager-session-last-opened-hours = { $count ->
        [one] last opened 1 hour ago
       *[other] last opened { $count } hours ago
    }
workspace-left-panel-ssh-manager-session-last-opened-days = { $count ->
        [one] last opened 1 day ago
       *[other] last opened { $count } days ago
    }
workspace-left-panel-ssh-manager-session-detached-metadata = { $detached } · { $retention }
workspace-left-panel-ssh-manager-session-detached-now = just detached
workspace-left-panel-ssh-manager-session-detached-minutes = { $count ->
        [one] detached for 1 minute
       *[other] detached for { $count } minutes
    }
workspace-left-panel-ssh-manager-session-detached-hours = { $count ->
        [one] detached for 1 hour
       *[other] detached for { $count } hours
    }
workspace-left-panel-ssh-manager-session-detached-days = { $count ->
        [one] detached for 1 day
       *[other] detached for { $count } days
    }
workspace-left-panel-ssh-manager-session-expires-soon = ends shortly
workspace-left-panel-ssh-manager-session-expires-minutes = { $count ->
        [one] ends in 1 minute
       *[other] ends in { $count } minutes
    }
workspace-left-panel-ssh-manager-session-expires-hours = { $count ->
        [one] ends in 1 hour
       *[other] ends in { $count } hours
    }
workspace-left-panel-ssh-manager-session-kept = kept
workspace-left-panel-ssh-manager-session-kept-agent = kept while the agent runs
workspace-left-panel-ssh-manager-session-kept-unknown = kept, program unknown
workspace-left-panel-ssh-manager-session-legacy-metadata = { $opened } · { $expires }
workspace-left-panel-ssh-manager-session-legacy-expires-soon = ends shortly unless attached
workspace-left-panel-ssh-manager-session-legacy-expires-minutes = { $count ->
        [one] ends in 1 minute unless attached
       *[other] ends in { $count } minutes unless attached
    }
workspace-left-panel-ssh-manager-session-legacy-expires-hours = { $count ->
        [one] ends in 1 hour unless attached
       *[other] ends in { $count } hours unless attached
    }
workspace-left-panel-ssh-manager-session-end = End session
workspace-left-panel-ssh-manager-session-end-title = End session “{ $name }”?
workspace-left-panel-ssh-manager-session-end-summary = This ends the session's shell and every program running in it on { $host }. Its output is lost.
workspace-left-panel-ssh-manager-session-end-agent = An agent is running in it and ends too.
workspace-left-panel-ssh-manager-session-end-confirm = End
workspace-left-panel-ssh-manager-session-end-changed = This session has changed or no longer exists. Refresh sessions.
workspace-left-panel-ssh-manager-session-end-failed = Could not end this session: { $detail }
workspace-left-panel-ssh-manager-session-host-missing = This host no longer exists in Connections
workspace-left-panel-ssh-manager-session-open-error = Could not open this session: { $detail }
workspace-left-panel-ssh-manager-session-stale = This session has changed or no longer exists. Reloading the session list.
workspace-left-panel-ssh-manager-sessions-refreshing = Refreshing sessions…
workspace-left-panel-ssh-manager-sessions-timeout = The session list could not be loaded within { $seconds } seconds. Refresh sessions to try again.
workspace-left-panel-ssh-manager-sessions-needs-install = The session service needs setup for this Zaplex version. Connecting sets it up and loads sessions automatically.
terminal-daemon-initial-attach-timeout = Connection and shell initialization did not complete within { $seconds } seconds. The remote session was not stopped. Refresh Connections and open the session again.
workspace-left-panel-ssh-manager-multiplexer-heading = Existing tmux/byobu sessions
workspace-left-panel-ssh-manager-multiplexer-open = Open in new tab
terminal-cli-agent-restore-title = Continue saved { $provider } session { $session }? If it is no longer available, this pane remains an ordinary shell.
terminal-cli-agent-restore-resume = Continue session
terminal-cli-agent-restore-keep-shell = Keep shell
terminal-cli-agent-restore-route = { $account } · { $cwd }
terminal-cli-agent-restore-default-account = Default account
cockpit-task-peek-title = Tasks · { $completed }/{ $total } complete
cockpit-task-peek-account = Account: { $value }
cockpit-task-peek-host = Host: { $value }
cockpit-task-peek-directory = Folder: { $value }
cockpit-task-peek-activity = Latest activity: { $value }
cockpit-task-peek-no-plan = No structured task plan
cockpit-task-peek-state-waiting = Waiting on you
cockpit-task-peek-state-working = Working
cockpit-task-peek-state-idle = Idle
cockpit-tree-managed-agent = Managed agent – details in the account view
menu-tab-pin = Pin tab
menu-tab-unpin = Unpin tab
theme-editor-open = Open theme editor
theme-editor-title = Theme editor
theme-editor-choose-template = Choose a template
theme-editor-template-current = Current theme
theme-editor-templates = Templates
theme-editor-from-image = From image
theme-editor-import = Import
theme-editor-export = Export
theme-editor-discard = Discard
theme-editor-save = Save
theme-editor-primary-colors = Primary colors
theme-editor-background = Background
theme-editor-foreground = Foreground
theme-editor-accent = Accent
theme-editor-outline = Outline
theme-editor-selection = Selection
theme-editor-cursor = Cursor
theme-editor-solid = Solid
theme-editor-vertical = Vertical
theme-editor-horizontal = Horizontal
theme-editor-ansi = ANSI colors
theme-editor-ansi-normal = Normal
theme-editor-ansi-bright = Bright
theme-editor-ui-show = Show UI colors
theme-editor-ui-hide = Hide UI colors
theme-editor-ui-auto = Use automatic UI colors
theme-editor-preview-title = Live preview
theme-editor-preview-text = $ zaplex theme --preview
theme-editor-invalid-color = One or more colors are invalid. The live theme still uses the last valid values.
theme-editor-invalid-save = Fix invalid colors before saving.
theme-editor-invalid-name = Enter a theme name containing letters or numbers.
theme-editor-unsaved-title = Unsaved theme changes
theme-editor-unsaved-body = Save these changes, discard them, or cancel and keep editing.
theme-editor-color-black = Black
theme-editor-color-red = Red
theme-editor-color-green = Green
theme-editor-color-yellow = Yellow
theme-editor-color-blue = Blue
theme-editor-color-magenta = Magenta
theme-editor-color-cyan = Cyan
theme-editor-color-white = White
theme-editor-ui-surface-1 = Surface 1
theme-editor-ui-surface-2 = Surface 2
theme-editor-ui-surface-3 = Surface 3
theme-editor-ui-border = Border
theme-editor-ui-focus-border = Focus border
theme-editor-ui-split-pane-border = Split-pane border
theme-editor-ui-main-text = Main text
theme-editor-ui-sub-text = Secondary text
theme-editor-ui-hint-text = Hint text
theme-editor-ui-disabled-text = Disabled text
theme-editor-ui-selection = Selection
theme-editor-ui-text-selection = Text selection
theme-editor-ui-hover = Hover
theme-editor-ui-active = Active
theme-editor-ui-warning = Warning
theme-editor-ui-error = Error
theme-editor-ui-success = Success
theme-editor-ui-link = Link
theme-editor-error-gradient = Could not change the gradient: { $error }
theme-editor-error-ui-reset = Could not reset the UI colors: { $error }
theme-editor-error-image-prepare = Could not prepare the theme image: { $error }
theme-editor-error-export = Could not export the theme: { $error }
theme-editor-error-import = Could not import the theme: { $error }
theme-editor-error-image = Could not create a theme from the image: { $error }
theme-editor-error-local-files = Theme import requires local file access.
theme-editor-error-export-write = Could not write the exported theme: { $error }
workspace-left-panel-ssh-manager-multiplexer-windows = { $count ->
    [one] { $count } window
   *[other] { $count } windows
}
workspace-left-panel-ssh-manager-multiplexer-clients = { $count ->
    [one] { $count } client
   *[other] { $count } clients
}
workspace-left-panel-ssh-manager-multiplexer-kind-unknown = unknown
workspace-left-panel-ssh-manager-multiplexer-scan-error = Multiplexer discovery failed: { $detail }
workspace-left-panel-ssh-manager-multiplexer-invalid = This multiplexer session has no supported type.
workspace-left-panel-ssh-manager-multiplexer-host-missing = The saved host no longer exists.
workspace-left-panel-ssh-manager-multiplexer-attach-error = Could not open multiplexer session: { $detail }
workspace-left-panel-ssh-manager-menu-clone = Clone
workspace-left-panel-ssh-manager-menu-delete = Delete
workspace-left-panel-ssh-manager-pane-hint = Editing fields and "Connect" will arrive in the next iteration. For now this pane shows the saved configuration; tweak it via the SQLite store or the upcoming editor.
workspace-left-panel-ssh-manager-pane-folder-body = Folder. Select a server inside this folder to view its details, or right-click the folder for create / delete actions.
workspace-left-panel-ssh-manager-server-missing = Server not found. It may have been deleted from another window.
workspace-left-panel-ssh-manager-field-name = Name
workspace-left-panel-ssh-manager-field-group = Group
workspace-left-panel-ssh-manager-group-root = Root
workspace-left-panel-ssh-manager-passphrase = Passphrase
workspace-left-panel-ssh-manager-save = Save
workspace-left-panel-ssh-manager-status-saved = ✓ Saved
workspace-left-panel-ssh-manager-error-name-required = Name cannot be empty.
workspace-left-panel-ssh-manager-error-port-invalid = Port must be a number between 1 and 65535.
workspace-left-panel-ssh-manager-error-host-required = Host cannot be empty.
workspace-left-panel-ssh-manager-error-host-invalid = Enter a host name, IP address or SSH alias without whitespace or control characters; it must not start with '-'.
workspace-left-panel-ssh-manager-error-startup-command-single-line = Startup command must be a single line.
workspace-left-panel-ssh-manager-connect = Connect
workspace-left-panel-ssh-manager-disconnect = Disconnect
workspace-left-panel-ssh-manager-test = Test
workspace-left-panel-ssh-manager-testing = Testing...
workspace-left-panel-ssh-manager-status-online = Online
workspace-left-panel-ssh-manager-status-offline = Offline
workspace-left-panel-ssh-manager-status-unknown = Unknown
search-filter-placeholder-ssh-servers = Search SSH servers...
search-filter-display-ssh-servers = SSH Servers
workspace-left-panel-ssh-manager-menu-rename = Rename
workspace-left-panel-ssh-manager-tree-empty = No SSH servers yet. Use the folder button to add a folder, + to add a server.
workspace-left-panel-ssh-manager-root-password = Root Password
workspace-left-panel-ssh-manager-root-password-placeholder = Password for switching to root
workspace-left-panel-ssh-manager-startup-command = Startup Command
workspace-left-panel-ssh-manager-startup-command-placeholder = Command to run after connection
workspace-left-panel-ssh-manager-notes = Notes
workspace-left-panel-ssh-manager-notes-placeholder = Notes
workspace-left-panel-ssh-manager-candidates-empty = No importable hosts in { $path }
workspace-left-panel-ssh-manager-candidates-not-found = No SSH config found at { $path }
workspace-left-panel-ssh-manager-candidates-error = Could not read SSH config at { $path }: { $error }
workspace-left-panel-ssh-manager-candidates-add = Add to SSH Manager
workspace-left-panel-ssh-manager-candidates-added = Added
workspace-left-panel-ssh-manager-candidates-section = SSH config
workspace-left-panel-ssh-manager-candidates-git-service = Git service
workspace-left-panel-ssh-manager-candidates-existing = { $count ->
    [one] { $count } already added
   *[other] { $count } already added
}
workspace-left-panel-ssh-manager-add-import-selected = { $count ->
    [0] Add hosts
    [one] Add { $count } host
   *[other] Add { $count } hosts
}
workspace-left-panel-ssh-manager-candidates-refresh = Refresh from ~/.ssh/config
workspace-left-panel-ssh-manager-add-heading = Add a host
workspace-left-panel-ssh-manager-add-blank = Create a blank server
workspace-left-panel-ssh-manager-discover-tailscale = Show Tailscale devices
workspace-left-panel-ssh-manager-add-search-placeholder = Search hosts or type user@host
workspace-left-panel-ssh-manager-add-create-typed = Create new host
workspace-left-panel-ssh-manager-tailscale-section = Tailscale
workspace-left-panel-ssh-manager-tailscale-loading = Asking Tailscale for devices…
workspace-left-panel-ssh-manager-tailscale-empty = No devices found in the tailnet
workspace-left-panel-ssh-manager-tailscale-online = online
workspace-left-panel-ssh-manager-tailscale-offline = offline
workspace-left-panel-ssh-manager-tailscale-start-failed = Could not start Tailscale discovery: { $error }
workspace-left-panel-ssh-manager-tailscale-timed-out = Tailscale discovery timed out.
workspace-left-panel-ssh-manager-tailscale-read-failed = Could not read Tailscale status: { $error }
workspace-left-panel-ssh-manager-tailscale-unavailable = Tailscale not found or not running (`tailscale status` failed).
workspace-left-panel-ssh-manager-tailscale-import-failed = Tailscale import worker failed: { $error }
terminal-su-root-password-confirm = Auto-fill Root Password
terminal-su-root-password-confirm-subtitle = Click to confirm and inject the saved Root password
terminal-su-root-password-cancel = Cancel
server-file-browser-path-placeholder = Remote path
server-file-browser-empty = Connect to an SSH session to browse server files.
server-file-browser-no-session = No connected remote server session.
server-file-browser-connection-lost = Connection to the remote server was lost. Reconnect your SSH session, then refresh or reopen this panel.
server-file-browser-loading = Loading…
server-file-browser-empty-directory = This directory is empty.
server-file-browser-empty-response = Remote server returned an empty response.
server-file-browser-unsupported-path = This remote path type is not supported yet.
server-file-browser-copied-path = Path copied.
server-file-browser-transfer-complete = Transfer complete.
server-file-browser-transfer-safe-file-required = Secure transfers require a connected, up-to-date Zaplex remote server. Reconnect the SSH session and try again.
server-file-browser-transfer-unsupported-entry = Cannot transfer “{ $path }”: symbolic links and special files are not supported.
server-file-browser-download-size-changed = Download aborted because “{ $path }” changed size during transfer.
server-file-browser-download-source-changed = Download aborted because “{ $path }” changed during transfer.
server-file-browser-modified = modified
server-file-browser-menu-refresh = Refresh
server-file-browser-menu-upload = Upload
server-file-browser-menu-new = New
server-file-browser-menu-download = Download
server-file-browser-menu-upload-file = Upload file
server-file-browser-menu-upload-folder = Upload folder
server-file-browser-menu-new-file = New file
server-file-browser-menu-new-folder = New folder
server-file-browser-menu-copy-path = Copy path
server-file-browser-menu-terminal = Terminal
server-file-browser-menu-cd-to-terminal = Run cd in terminal
server-file-browser-menu-other = More
server-file-browser-menu-copy-filename = Copy filename
server-file-browser-menu-rename = Rename
server-file-browser-menu-delete = Delete
server-file-browser-copied-name = Copied filename
server-file-browser-delete-title = Delete “{ $name }”?
server-file-browser-delete-info-file = This file will be removed from the remote host.
server-file-browser-delete-info-directory = This folder and its contents will be removed from the remote host.
server-file-browser-renamed = Renamed successfully.
server-file-browser-deleted = Deleted successfully.
server-file-browser-created-file = File created.
server-file-browser-created-folder = Folder created.
server-file-browser-default-file-name = untitled
server-file-browser-default-folder-name = untitled folder
server-file-browser-rename-empty = Name cannot be empty.
server-file-browser-rename-invalid-name = Name cannot contain “/”.
server-file-browser-rename-unchanged = Name is unchanged.
server-file-browser-operation-failed = Operation failed: { $error }
server-file-browser-rename-requires-session = Renaming requires a connected remote server.
server-file-browser-create-requires-session = Creating files requires a connected remote server.
server-file-browser-delete-requires-session = Deleting folders requires an active SSH session.
server-file-browser-upload-progress-title = Upload progress
server-file-browser-transfer-progress-title = Transfer progress
server-file-browser-transfer-progress-empty = No transfers yet.
server-file-browser-transfer-overall = { $done } / { $total } files
server-file-browser-upload-progress-empty = No uploads yet.
server-file-browser-upload-status-pending = Waiting
server-file-browser-upload-status-uploading = Uploading { $percent }%
server-file-browser-upload-status-completed = Completed
server-file-browser-upload-status-failed = Failed: { $error }
server-file-browser-download-status-pending = Waiting
server-file-browser-download-status-downloading = Downloading { $percent }%
server-file-browser-download-status-completed = Completed
server-file-browser-download-status-overwritten = Overwritten
server-file-browser-download-status-skipped = Skipped
server-file-browser-download-status-failed = Failed: { $error }
server-file-browser-download-conflict-title = Existing download targets
server-file-browser-download-conflict-info = The following local files already exist. Choose how to proceed:
server-file-browser-download-conflict-overwrite = Overwrite all
server-file-browser-download-conflict-skip = Skip existing
server-file-browser-download-summary = Download complete: { $overwritten } overwritten, { $skipped } skipped, { $failed } failed.
server-file-browser-upload-clear-completed = Clear completed
server-file-browser-upload-overall = { $done } / { $total } files
server-file-browser-upload-phase-uploading = Uploading
server-file-browser-upload-phase-verifying = Verifying
server-file-browser-upload-phase-promoting = Applying
server-file-browser-upload-status-verifying = Verifying
server-file-browser-upload-status-promoting = Applying
server-file-browser-upload-status-skipped = Skipped
server-file-browser-upload-all-skipped = All files already exist; nothing was uploaded.
server-file-browser-upload-queued = Added to the upload queue; will start after the current task finishes.
server-file-browser-upload-promote-not-replacing = Destination already exists and overwrite was not selected; upload could not be applied: { $path }
server-file-browser-upload-promote-not-replacing-generic = Destination already exists and overwrite was not selected; upload could not be applied.
server-file-browser-upload-promote-recovery = { $error } Uploaded data was kept at { $path } for recovery.
server-file-browser-upload-promote-verify = Upload commit verification failed for { $path }.
server-file-browser-upload-conflict-title = Conflicting paths found
server-file-browser-upload-conflict-info = The following paths already exist at the destination. Choose how to proceed:
server-file-browser-upload-conflict-overwrite = Overwrite all
server-file-browser-upload-conflict-skip = Skip existing
server-file-browser-upload-conflict-kind-file = file
server-file-browser-upload-conflict-kind-directory = folder
server-file-browser-upload-conflict-kind-symlink = symlink
server-file-browser-upload-conflict-kind-other = other
server-file-browser-upload-conflict-more = …and { $count } more
server-file-browser-upload-verify-missing = Verification failed: missing { $path } on remote
server-file-browser-upload-verify-size = Verification failed: size mismatch for { $path }
workspace-left-panel-close-panel = Close panel
workspace-left-panel-back-to-connections = Back to connections
workspace-tabs-panel-tooltip = Tabs panel
workspace-tools-panel-tooltip = Tools panel
workspace-agent-management-panel-tooltip = Agent management panel
workspace-code-review-panel-tooltip = Code review panel
workspace-new-tab-tooltip = New Tab
workspace-tab-configs-tooltip = Tab configs
workspace-offline-tooltip = Some features may be unavailable offline
workspace-right-panel-open-repository = Open repository
workspace-right-panel-open-repository-tooltip = Navigate to a repo and initialize it for coding
workspace-right-panel-close-panel = Close panel
workspace-right-panel-code-review = Code review
workspace-right-panel-minimize = Minimize
workspace-right-panel-maximize = Maximize
terminal-pane-new-agent-conversation-title = New agent conversation
vertical-tabs-no-tabs-open = No tabs open
vertical-tabs-untitled-tab = Untitled tab
vertical-tabs-view-options-tooltip = View options
vertical-tabs-new-session = New session
vertical-tabs-terminal-kind-oz = Agent
vertical-tabs-pane-kind-terminal = Terminal
vertical-tabs-pane-kind-code = Code
vertical-tabs-pane-kind-code-diff = Code Diff
vertical-tabs-pane-kind-file = File
vertical-tabs-pane-kind-notebook = Notebook
vertical-tabs-pane-kind-workflow = Workflow
vertical-tabs-pane-kind-environment-variables = Environment Variables
vertical-tabs-pane-kind-environments = Environments
vertical-tabs-pane-kind-rules = Rules
vertical-tabs-pane-kind-plan = Plan
vertical-tabs-pane-kind-execution-profile = Execution Profile
vertical-tabs-pane-kind-other = Other
vertical-tabs-setting-view-as = View as
vertical-tabs-setting-panes = Panes
vertical-tabs-setting-tabs = Tabs
vertical-tabs-setting-tab-item = Tab item
vertical-tabs-setting-focused-session = Focused session
vertical-tabs-setting-summary = Summary
vertical-tabs-setting-density = Density
vertical-tabs-setting-pane-title-as = Pane title as
vertical-tabs-setting-command-conversation = Command / Conversation
vertical-tabs-setting-working-directory = Working Directory
vertical-tabs-setting-branch = Branch
vertical-tabs-setting-additional-metadata = Additional metadata
vertical-tabs-setting-show = Show
vertical-tabs-setting-pr-link-requires-gh = Requires the GitHub CLI to be installed and authenticated
vertical-tabs-setting-pr-link = PR link
vertical-tabs-setting-diff-stats = Diff stats
vertical-tabs-setting-show-details-on-hover = Show details on hover
workspace-right-panel-unknown = Unknown
global-search-placeholder = Search in files
global-search-toggle-case-sensitivity = Toggle Case Sensitivity
global-search-toggle-regex = Toggle Regex
global-search-label = Search
global-search-no-results-gitignore = No results found. Review your gitignore files.
global-search-result-count-one = 1 result in { $files } { $files ->
        [one] file
       *[other] files
    }
global-search-result-count-many = { $n } results in { $files } { $files ->
        [one] file
       *[other] files
    }
global-search-subset-warning = The result set only contains a subset of all matches. Be more specific in your search to narrow down results.
global-search-title = Global search
global-search-description = Search in files across your current directories.
global-search-unavailable-title = Global search unavailable
global-search-unavailable-description = Global search requires access to your local workspace. Open a new session or navigate to an active session to view.
global-search-remote-description = Global search requires access to your local workspace, which isn't supported in remote sessions.
global-search-unsupported-session-description = Global search doesn't currently work in Git Bash or WSL.
global-search-failed = Global search failed.

# Wasm NUX dialog (app/src/wasm_nux_dialog.rs)
wasm-nux-open-desktop-title = Open in Zaplex Desktop?
wasm-nux-open-desktop-detail = Future links will automatically open on desktop.
wasm-nux-open-desktop-confirm = Open in Zaplex
wasm-nux-download-title = Download Zaplex Desktop?
wasm-nux-download-description = Zaplex is the intelligent terminal with AI and your dev team's knowledge built-in.
wasm-nux-learn-more = Learn more
wasm-nux-download-confirm = Download
wasm-nux-object-kind-drive-objects = Zaplex Drive objects
wasm-nux-object-kind-warp-links = Zaplex links
wasm-nux-always-open-on-web-title = Always open { $object_kind } on the web?
wasm-nux-always-open-on-web-detail = You can change this at any time in settings.
wasm-nux-yes = Yes

# Auth override warning (app/src/auth/auth_override_warning_body.rs)
auth-override-warning-title = New login detected
auth-override-warning-confirm-title = Delete personal Zaplex Drive objects and preferences?
auth-override-warning-description = It looks like you logged into a Zaplex account through a web browser. If you continue, any personal Zaplex Drive objects and preferences from this anonymous session will be permanently deleted.
auth-override-warning-cannot-undo = This cannot be undone.
auth-override-warning-export = Export your data
auth-override-warning-export-description =  to import later.
auth-override-warning-cancel = Cancel
auth-override-warning-continue = Continue
auth-override-warning-accessibility-help = Zaplex has detected a new login from a web browser. Press escape to cancel and continue using Zaplex without login.

# Auth SSO link/login failures/paste token/logout/offline/privacy
auth-needs-sso-link-button = Link SSO
auth-needs-sso-link-title = Your organization has enabled SSO for your account
auth-needs-sso-link-detail = Click the button below to link your Zaplex account to your SSO provider.
auth-login-failure-troubleshooting-prefix =  Not the first time? See our
auth-login-failure-troubleshooting-link =  troubleshooting docs
auth-login-failure-troubleshooting-suffix = .
auth-login-failure-invalid-token = An invalid auth token was entered into the modal.
auth-login-failure-copy-token-manually = Failed to log in. Try manually copying the auth token from the authentication web page and pasting into the modal.
auth-login-failure-login-request = Request to log in failed.
auth-login-failure-signup-request = Request to sign up failed.
auth-login-failure-wrong-redirect-url = The redirect URL pasted did not originate from this app. Please click the button below to try again.
auth-paste-token-placeholder = Enter auth token
auth-paste-token-title = Paste your auth token below
auth-paste-token-detail = Paste your auth token from the browser to get complete login.
auth-paste-token-cancel = Cancel
auth-paste-token-continue = Continue
auth-offline-first-use-description = You are currently offline. An internet connection is required to use Zaplex for the first time.
auth-offline-first-use-learn-more = Learn more
auth-offline-overlay-title = Using Zaplex Offline
auth-offline-overlay-paragraph-1 = Zaplex can be used offline for local terminal and agent workflows.
auth-offline-overlay-paragraph-2 = Some setup flows may still need an internet connection when they depend on external providers.
auth-offline-overlay-paragraph-3 = Logged-out usage keeps local workflows on this machine.
auth-offline-overlay-dismiss = Dismiss
auth-privacy-settings-title = Privacy Settings
auth-privacy-settings-done = Done
auth-privacy-settings-help-improve = Help improve Zaplex
auth-privacy-settings-help-improve-description = High-level feature usage data helps Zaplex's product team prioritize the roadmap.
auth-privacy-settings-learn-more = Learn more
auth-privacy-settings-send-crash-reports = Save local crash diagnostics
auth-privacy-settings-crash-reports-description = Stores crash logs and native dumps on this device. Zaplex does not upload them automatically.
auth-logout-confirm = Yes, log out
auth-logout-show-running-processes = Show running processes
auth-logout-cancel = Cancel
auth-logout-title = Log out?
auth-logout-running-processes-warning = You have { $count } { $count ->
        [one] process
       *[other] processes
    } running.
auth-logout-shared-sessions-warning = You have { $count } remote { $count ->
        [one] session
       *[other] sessions
    }.
auth-logout-unsynced-drive-objects-warning = You have { $count } unsynced Zaplex Drive { $count ->
        [one] object
       *[other] objects
    }. Logging out will cause you to lose the { $count ->
        [one] object
       *[other] objects
    }.
auth-logout-unsaved-files-warning = You have { $count } unsaved { $count ->
        [one] file
       *[other] files
    }. Logging out will cause you to lose the { $count ->
        [one] file
       *[other] files
    }.

# CLI agent plugin instructions
cli-agent-plugin-run-on-remote = Be sure to run these commands on your remote machine.
cli-agent-plugin-codex-install-title = Enable Zaplex Notifications for Codex
cli-agent-plugin-codex-install-subtitle = Update Codex to the latest version, then enable in-focus notifications so Zaplex can display them while you work.
cli-agent-plugin-codex-update-step = Update Codex to the latest version.
cli-agent-plugin-codex-notification-step = Set the notification condition to "always" in your Codex config. Open or create ~/.codex/config.toml and add:
cli-agent-plugin-codex-restart-note = Restart Codex to apply the changes.
cli-agent-plugin-deepseek-install-title = Enable Zaplex Notifications for DeepSeek
cli-agent-plugin-deepseek-install-subtitle = Add the following to your DeepSeek config file (~/.deepseek/config.toml) to enable turn-completion notifications.
cli-agent-plugin-deepseek-notification-step = Set the notification condition to "always" in ~/.deepseek/config.toml:
cli-agent-plugin-deepseek-restart-note = Restart DeepSeek to apply the changes.
cli-agent-plugin-claude-install-title = Install Zaplex Plugin for Claude Code
cli-agent-plugin-claude-install-subtitle = Ensure that jq is installed on your machine. Then, run these commands.
cli-agent-plugin-claude-add-marketplace-step = Add the Warp plugin marketplace repository
cli-agent-plugin-install-warp-plugin-step = Install the Warp plugin
cli-agent-plugin-claude-restart-note = Restart Claude Code to activate the plugin.
cli-agent-plugin-claude-known-issues-note = There are some known issues with Claude Code's plugin system. If the plugin is not found after step 1, you can try manually adding an "extraKnownMarketplaces" entry to ~/.claude/settings.json.
cli-agent-plugin-claude-update-title = Update Zaplex Plugin for Claude Code
cli-agent-plugin-run-following-commands = Run the following commands.
cli-agent-plugin-remove-existing-marketplace-step = Remove the existing marketplace (if present)
cli-agent-plugin-readd-marketplace-step = Re-add the marketplace
cli-agent-plugin-install-latest-version-step = Install the latest plugin version
cli-agent-plugin-claude-restart-update-note = Restart Claude Code to activate the update.
cli-agent-plugin-gemini-install-title = Install Zaplex Plugin for Gemini CLI
cli-agent-plugin-gemini-run-command-restart = Run the following command, then restart Gemini CLI.
cli-agent-plugin-install-warp-extension-step = Install the Warp extension
cli-agent-plugin-gemini-restart-note = Restart Gemini CLI to activate the plugin.
cli-agent-plugin-gemini-update-title = Update Zaplex Plugin for Gemini CLI
cli-agent-plugin-update-warp-extension-step = Update the Warp extension
cli-agent-plugin-gemini-restart-update-note = Restart Gemini CLI to activate the update.
cli-agent-plugin-opencode-install-title = Install Zaplex Plugin for OpenCode
cli-agent-plugin-opencode-install-subtitle = Add the Warp plugin to your OpenCode configuration, then restart OpenCode.
cli-agent-plugin-opencode-open-config-step = Open or create your opencode.json. This can be in your project root, or the global config path:
cli-agent-plugin-opencode-add-plugin-step = Add "@warp-dot-dev/opencode-warp" to the "plugin" array in the top-level JSON object:
cli-agent-plugin-opencode-restart-note = Restart OpenCode to activate the plugin.
cli-agent-plugin-opencode-update-title = Update Zaplex Plugin for OpenCode
cli-agent-plugin-opencode-update-subtitle = Pin the plugin to the latest version in your opencode.json. OpenCode caches plugins per version spec, so changing the pin forces it to re-fetch on restart.
cli-agent-plugin-opencode-replace-plugin-step = Replace the existing "@warp-dot-dev/opencode-warp" entry in the "plugin" array with the explicit version:
cli-agent-plugin-opencode-restart-update-note = Restart OpenCode to load the updated plugin.

# Remaining visible UI strings
ai-ask-user-questions-unavailable = Questions unavailable
ai-ask-user-questions-skipped-auto-approve = Questions skipped due to auto-approve
terminal-bootstrapping-checking = Checking...
terminal-remote-readiness-raw = Simple terminal mode: shell integration could not be restored. Type directly in the terminal; command blocks and completion are unavailable.
terminal-remote-readiness-transport = Connecting remote transport…
terminal-remote-readiness-attach = Attaching the remote PTY…
terminal-remote-readiness-replay = Replaying remote output…
terminal-remote-readiness-reconnecting = Reconnecting to the remote session…
terminal-remote-readiness-failed = Remote session unavailable. Retry the connection or cancel this restore.
terminal-remote-readiness-corrupt = This remote session could not be restored because its saved identity is damaged. The pane was kept safely and no local shell was started.
terminal-remote-readiness-cancelled = Remote session restore cancelled.
terminal-remote-readiness-retry = Retry
terminal-remote-readiness-cancel = Cancel
terminal-remote-readiness-new-session = New session
terminal-remote-readiness-close = Close
terminal-remote-notice-detail = Details: { $detail }
terminal-bootstrapping-installing-progress = Installing... ({ $p }%)
terminal-bootstrapping-installing = Installing...
terminal-bootstrapping-updating = Updating...
terminal-bootstrapping-initializing = Initializing...
terminal-bootstrapping-installing-warp-ssh-extension-progress = Installing Zaplex SSH Extension... ({ $p }%)
terminal-bootstrapping-installing-warp-ssh-extension = Installing Zaplex SSH Extension...
terminal-bootstrapping-updating-warp-ssh-extension = Updating Zaplex SSH Extension...
terminal-bootstrapping-starting-shell-name = Starting { $shell }...
agent-tip-prefix = Tip:
agent-tip-slash-menu = `/` to open the slash-command menu and access quick agent actions.
agent-tip-toggle-input-mode = <keybinding> to toggle natural language detection and switch between agent and terminal input.
agent-tip-plan = `/plan` <prompt> to create a plan for the agent before executing.
agent-tip-command-palette = <keybinding> to open the Command Palette and access Zaplex actions and shortcuts.
agent-tip-warp-drive = Store reusable workflows, notebooks, and prompts in your
agent-tip-redirect-running-agent = Enter a new prompt to redirect the agent while it's running.
agent-tip-add-context = `@` to add context from files, blocks, or Zaplex Drive objects to your prompt.
agent-tip-attach-prior-output = <keybinding> to attach the prior command output as agent context.
agent-tip-init-index = `/init` to index the repo so the agent can understand your codebase.
agent-tip-agent-profiles = Add agent profiles to customize permissions and models per session.
agent-tip-fork-block = Right-click a block to fork the conversation from that point.
agent-tip-copy-output = Right-click a block to copy a conversation's output.
agent-tip-drag-image = Drag an image into the pane to attach it as agent context.
agent-tip-interactive-tools = Prompt the agent to control interactive tools like node, python, postgres, gdb, or vim.
agent-tip-code-review-panel = <keybinding> to open the code review panel and review the agent's changes.
agent-tip-add-mcp = `/add-mcp` to add an MCP server to your workspace.
agent-tip-open-mcp-servers = `/open-mcp-servers` to view and manage local MCP servers.
agent-tip-add-prompt = `/add-prompt` to create a reusable prompt for repeatable workflows.
agent-tip-add-rule = `/add-rule` to create a global agent rule.
agent-tip-fork = `/fork` to create a fresh copy of the current conversation, optionally with a new prompt.
agent-tip-open-code-review = `/open-code-review` to open the code review panel and inspect agent-generated diffs.
agent-tip-new-conversation = `/new` to start a new agent conversation with clean context.
agent-tip-compact = `/compact` to summarize the current conversation and free up space in the context window.
agent-tip-usage = `/usage` to show your current AI credits usage.
agent-tip-oz-headless = Use the `zaplex` command to run an agent in headless mode, useful for remote machines.
agent-tip-selected-text-context = Right-click selected text to attach it as agent context.
agent-tip-project-rules = Use `AGENTS.md` or `CLAUDE.md` to apply project-scoped rules.
agent-tip-url-context = Paste a URL to attach that webpage as context for the agent.
agent-tip-zaplexify-ssh = Enable shell integration in a remote SSH session to use the agent inside that environment.
agent-tip-switch-profiles = Switch agent profiles to quickly change models and agent permissions.
agent-tip-init-rules = `/init` to generate a `WARP.md` file and define project rules for the agent.
agent-tip-auto-approve = <keybinding> to auto-approve the agent's commands and diffs for the rest of the session.
agent-tip-cancel-task = <keybinding> to cancel the current agent task.
agent-tip-action-open-palette = Open palette
agent-tip-action-warp-drive = Zaplex Drive.
agent-tip-action-show-diff-view = Show diff view
agent-tip-voice-input = Hold <keybinding> to speak your prompt directly to the agent.
hoa-welcome-banner-title = Introducing universal agent support: level up any coding agent with Zaplex
hoa-feature-vertical-tabs-title = Vertical tabs
hoa-feature-vertical-tabs-description = Rich tab titles and metadata like git branch, worktree, and PR. Fully customizable.
hoa-feature-tab-configs-title = Tab configs
hoa-feature-tab-configs-description = Tab-level schema to set your directory, startup commands, theme, and worktree with one click
hoa-feature-agent-inbox-title = Agent inbox
hoa-feature-agent-inbox-description = Notifications when any agent needs your attention, also accessible in a central inbox
hoa-feature-native-code-review-title = Native code review
hoa-feature-native-code-review-description = Send inline comments from Zaplex's code review directly to Claude Code, Codex, or OpenCode
resource-center-whats-new-section = What's New?
resource-center-getting-started-section = Getting Started
resource-center-maximize-warp-section = Maximize Zaplex
resource-center-advanced-setup-section = Advanced Setup
resource-center-create-first-block-title = Create your first block
resource-center-create-first-block-description = Run a command to see your command and output grouped.
resource-center-navigate-blocks-title = Navigate blocks
resource-center-navigate-blocks-description = Click to select a block and navigate with arrow keys.
resource-center-block-action-title = Take an action on block
resource-center-block-action-description = Right click on a block to copy/paste, share, more.
resource-center-command-palette-title = Open command palette
resource-center-command-palette-description = Access all of Zaplex via the keyboard.
resource-center-set-theme-title = Set your theme
resource-center-set-theme-description = Make Zaplex your own by choosing a theme.
resource-center-custom-prompt-title = Use your custom prompt
resource-center-custom-prompt-description = Set up Zaplex to honor your PS1 setting
resource-center-view-documentation = View documentation
resource-center-integrate-ide-title = Integrate Zaplex with your IDE
resource-center-integrate-ide-description = Configure Zaplex to launch from your most used development tools
resource-center-how-warp-uses-warp-title = How Zaplex uses Zaplex
resource-center-how-warp-uses-warp-description = Learn how Zaplex's engineering team uses their favorite features
resource-center-read-article = Read article
resource-center-command-search-title = Command search
resource-center-command-search-description = Find and run previously executed commands, workflows, and more.
resource-center-ai-command-search-title = AI command search
resource-center-ai-command-search-description = Generate shell commands with natural language.
resource-center-split-panes-title = Split panes
resource-center-split-panes-description = Split tabs into multiple panes to make your ideal layout.
resource-center-launch-configuration-title = Launch configuration
resource-center-launch-configuration-description = Save your current configuration of windows, tabs, and panes.
notebook-link-new-session = New session
notebook-link-new-session-tooltip = Open a new terminal session in this directory
notebook-link-open-terminal-session = Open in terminal session
notebook-link-open-in-editor = Open in editor
notebook-link-edit-markdown-file = Edit Markdown file
auth-token-placeholder = Auth Token
sharing-inherited-from-prefix = Inherited from {" "}
sharing-inherited-permission-label = Inherited permission
sharing-inherited-permissions-edit-parent-tooltip = Edit inherited permissions on the parent folder
sharing-inherited-permissions-cannot-edit-tooltip = Cannot edit inherited permissions
command-palette-navigation-running = Running...
command-palette-navigation-completed-over-hour = Completed over 1 hour ago
command-palette-navigation-completed-minute-ago = Completed { $mins } minute ago
command-palette-navigation-completed-minutes-ago = Completed { $mins } minutes ago
command-palette-navigation-no-timestamp = No timestamp found
command-palette-navigation-completed = Completed
command-palette-navigation-empty-session = Empty Session
terminal-history-tab-commands = Commands
terminal-history-tab-prompts = Prompts
common-current = Current
auth-browser-token-placeholder = Browser auth token
requested-script-expand-to-show = Expand to show script
common-hide = Hide
terminal-message-new-conversation = {" "}new conversation
agent-message-bar-again-send-to-agent = again to send to agent

# =============================================================================
# SECTION: remaining-ui-surfaces (Owner: codex-i18n-remaining-ui-surfaces)
# Files: onboarding slides, auth modal, voice, launch configs, notebook file state,
#        resource center, theme picker, terminal banners, AI footer/tool output
# =============================================================================

onboarding-intention-title = Welcome to Zaplex
onboarding-intention-subtitle = How do you want to work?
onboarding-intention-agent-title = Build faster with AI agents
onboarding-intention-agent-description = An agent-first experience with best in class terminal support. Get terminal and agent driven development AI features like:
onboarding-intention-terminal-title = Just use the terminal
onboarding-intention-terminal-badge = No AI features
onboarding-intention-terminal-description = A modern terminal optimized for speed, context, and control without AI.
onboarding-ai-feature-warp-agents = Zaplex agents
onboarding-ai-feature-oz-cloud-agents-platform = Local agents platform
onboarding-ai-feature-next-command-predictions = Next command predictions
onboarding-ai-feature-prompt-suggestions = Prompt suggestions
onboarding-ai-feature-remote-control-agents = Remote control with Claude Code, Codex, and other agents
onboarding-ai-feature-agents-over-ssh = Agents over SSH
onboarding-agent-title = Customize your Zaplex Agent
onboarding-agent-subtitle = Select your in-app agent's defaults.
onboarding-agent-default-model = Default model
onboarding-agent-autonomy = Autonomy
onboarding-agent-set-by-team-workspace = Managed by local workspace policy
onboarding-agent-team-workspace-autonomy-description = Autonomy settings are configured by the local workspace policy.
onboarding-agent-autonomy-full-title = Full
onboarding-agent-autonomy-full-subtitle = Runs commands, writes code, and reads files without asking.
onboarding-agent-autonomy-partial-title = Partial
onboarding-agent-autonomy-partial-subtitle = Can plan, read files, and execute low-risk commands. Asks before making any changes or executing sensitive commands.
onboarding-agent-autonomy-none-title = None
onboarding-agent-autonomy-none-subtitle = Takes no actions without your approval.
onboarding-agent-disable-warp-agent = Disable Zaplex Agent
onboarding-project-title = Open a project
onboarding-project-subtitle = Set up a project to optimize it for coding in Zaplex.
onboarding-project-open-local-folder = Open local folder
onboarding-project-initialize-automatically = Initialize project automatically
onboarding-project-initialize-description = Prepares the project environment, builds an index of your code, and generates project rules—giving the agent deeper understanding and better performance.
onboarding-intro-already-have-account = Already have an account?{" "}
onboarding-intro-subtitle = A modern terminal with state of the art agents built in.
onboarding-get-started = Get started
onboarding-theme-title = Choose a theme
onboarding-theme-subtitle = Click or use arrow keys to select, Enter to confirm.
onboarding-theme-sync-with-os = Sync light/dark theme with OS
onboarding-third-party-title = Customize third party agents
onboarding-third-party-subtitle = Select defaults for using agents like Claude Code and Codex.
onboarding-third-party-cli-toolbar = CLI agent toolbar
onboarding-customize-title = Customize your Zaplex
onboarding-customize-subtitle = Tailor your features and UI to your working style.
onboarding-customize-tab-styling = Tab styling
onboarding-customize-vertical = Vertical
onboarding-customize-horizontal = Horizontal
onboarding-customize-conversation-history = Conversation history
onboarding-customize-file-explorer = File explorer
onboarding-customize-global-file-search = Global file search
onboarding-customize-warp-drive = Zaplex Drive
onboarding-customize-tools-panel = Tools panel
onboarding-customize-code-review = Code review

auth-opt-out-line-1 = Zaplex stores onboarding choices locally.
auth-opt-out-line-2-prefix = You can adjust your{" "}
auth-privacy-settings-prefix = You can adjust your{" "}
auth-privacy-settings-ai-prefix = You can adjust your local AI preferences in{" "}
auth-privacy-settings = Privacy Settings
auth-local-privacy-note = Zaplex stores onboarding choices locally on this device.
auth-terms-prefix = Continuing keeps this setup on your device.{" "}
auth-terms-of-service = Local setup
auth-log-in = Log in
auth-paste-token-from-browser = Click here to paste your token from the browser
auth-login-slide-title-warp-drive = Get started with Zaplex Drive
auth-login-slide-title-ai = Get started with AI
auth-login-slide-subtitle-warp-drive = Connect your account to save and share notebooks, workflows, and more across devices.
auth-login-slide-subtitle-ai = Connect your account to enable AI-powered planning, coding, and automation.
auth-disable-warp-drive = Disable Zaplex Drive
auth-disable-ai-features = Disable AI features
auth-enable-warp-drive = Enable Zaplex Drive
auth-enable-ai-features = Enable AI features
auth-browser-sign-in-one-line-title = Sign in on your browser to continue
auth-open-page-manually-line-prefix = {" "}and open
auth-open-page-manually-line-suffix = the page manually.
auth-disable-warp-drive-confirm-title = Are you sure you want to disable Zaplex Drive?
auth-disable-ai-features-confirm-title = Are you sure you want to disable AI features?
auth-disable-warp-drive-confirm-body = Zaplex Drive lets you save workflows and knowledge across devices and share them with your team. By continuing, you won't have access to the following features:
auth-disable-ai-features-confirm-body = Zaplex is better with AI. By continuing, you won't have access to any of the following features:
auth-feature-session-sharing = Session Sharing
auth-sign-up = Continue locally
auth-sign-in = Sign in
auth-already-have-account = Already have an account?{" "}
auth-dont-want-sign-in-now = Don't want to sign in right now?{" "}
auth-skip-for-now = Skip for now
auth-skip-login-confirm-title = Are you sure you want to skip login?
auth-skip-login-confirm-line-1 = You can sign up later, but some features, such as AI,
auth-skip-login-confirm-line-2-prefix = are only available to logged-in users.{" "}
auth-yes-skip-login = Yes, skip login
auth-require-login-ai-collaboration = Local AI features do not require a Zaplex account.
auth-require-login-drive-limit = Zaplex Drive objects are stored locally in Zaplex.
auth-require-login-share = Sharing is unavailable in local Zaplex builds.
auth-welcome-title = Welcome to Zaplex!
auth-sign-up-for-warp = Continue in Zaplex
auth-browser-sign-in-title = Sign in on your browser\nto continue
auth-open-page-manually-suffix = and open the page manually.

voice-try-input = Try Voice Input
voice-input-enabled-toast = Voice input is enabled. You can also press and hold the `{ $key }` key to activate voice input (configure in Settings → Agents → Voice)
voice-input-microphone-access-error = Failed to start voice input (you may need to enable Microphone access)
voice-transcription-disabled-microphone = Voice transcription is disabled because Microphone access was not granted.
voice-transcription = Voice transcription
voice-transcription-hold-key = Voice transcription (hold `{ $key }` key)

get-started-welcome-title = Welcome to Zaplex
get-started-subtitle = The Agentic Development Environment
theme-creator-theme-name = Theme name
theme-creator-background-color = Background color
theme-creator-image-subheader = Automatically generate a theme based on extracted colors from an image (.png, .jpg).
theme-creator-select-image = Select an image
theme-creator-selecting-image = Selecting image...
theme-creator-select-new-image = Select a new image
theme-creator-create-theme = Create theme
theme-creator-process-image-failed = Failed to process selected image. Please try again with a different image.
theme-chooser-current-description = Change your current theme.
theme-chooser-light-description = Pick a theme for when your system is in light mode.
theme-chooser-dark-description = Pick a theme for when your system is in dark mode.
theme-chooser-no-matching-themes = No matching themes!
resource-center-keyboard-shortcuts = Keyboard Shortcuts
resource-center-keybindings-essentials = Essentials
resource-center-keybindings-blocks = Blocks
resource-center-keybindings-input-editor = Input Editor
resource-center-keybindings-terminal = Terminal
resource-center-keybindings-fundamentals = Fundamentals

launch-config-save-success-prefix = Saved successfully to{" "}
launch-config-save-failure-already-exists = Failed to save. A launch configuration with the same name already exists.
launch-config-save-failure-other = An issue was encountered while saving.
launch-config-save-configuration = Save Configuration
launch-config-open-yaml-file = Open YAML File
launch-config-save-current-configuration = Save Current Configuration
launch-config-link-to-documentation = Link to Documentation
launch-config-save-modal-a11y-title = Save Config Modal
launch-config-save-modal-a11y-description = Type the name of the file to which you want to save your current configuration of windows, tabs, and panes. Use enter to save the launch configuration, esc to quit the save configuration modal.
launch-config-save-description-no-keybinding = This will save your current configuration of windows, tabs and panes to a file so you can easily open it again.
launch-config-save-description-with-keybinding = This will save your current configuration of windows, tabs and panes to a file so you can easily open it again with { $keybinding }.
launch-config-yaml-saved-to-prefix = \nThe YAML file is saved to{" "}
notebook-file-could-not-read = Could not read { $name }
notebook-file-loading = Loading { $name }...
notebook-file-missing-source = Missing source file

terminal-shared-session-reconnecting = Offline, trying to reconnect...
terminal-banner-p10k-supported = Powerlevel10k now supports Zaplex!{"  "}
terminal-banner-p10k-older-version-prefix = You seem to be running an older (unsupported) version, please follow{" "}
terminal-banner-these-instructions = these instructions
terminal-banner-update-latest-suffix = {" "}to update to the latest version.
terminal-banner-pure-unsupported = Pure is not yet supported in Zaplex. You might consider one of the supported prompts as an alternative.{"  "}
terminal-loading-session = Loading session...

ai-footer-hide-rich-input = Hide Rich Input
ai-footer-choose-environment = Choose an environment
ai-footer-agent-environment = Agent environment
ai-footer-enable-terminal-command-autodetection = Enable terminal command autodetection
ai-footer-disable-terminal-command-autodetection = Disable terminal command autodetection
ai-footer-turn-off-auto-approve-agent-actions = Turn off auto-approve all agent actions
ai-footer-auto-approve-agent-actions-for-task = Auto-approve all agent actions for this task
ai-footer-start-remote-control = Start remote control
ai-footer-login-required-remote-control = Log in to use /remote-control
ai-footer-see-logs-for-details = See logs for details
ai-footer-plugin-installed-restart-session = Warp plugin installed. Please restart the session to activate.
ai-footer-installing-warp-plugin = Installing Warp plugin...
ai-footer-failed-install-warp-plugin = Failed to install Warp plugin
ai-footer-plugin-updated-restart-session = Warp plugin updated. Please restart the session to activate.
ai-footer-updating-warp-plugin = Updating Warp plugin...
ai-footer-failed-update-warp-plugin = Failed to update Warp plugin
voice-input-limit-reached = Voice input limit reached
voice-input-transcription-failed = Failed to transcribe voice input
ai-toolbar-context-chip = Context Chip
ai-toolbar-model-selector = Model Selector
ai-toolbar-autodetection = Autodetection
ai-toolbar-voice-input = Voice Input
ai-toolbar-attach-file = Attach File
ai-toolbar-context-usage = Context Usage
ai-toolbar-file-explorer = File Explorer
ai-toolbar-rich-input = Rich Input
ai-toolbar-fast-forward = Fast Forward
ai-tool-output-grep-for = Grep for{" "}
ai-tool-output-grepping-for = Grepping for{" "}
ai-tool-output-in-path-cancelled = {" "}in { $path } cancelled
ai-tool-output-in-path = {" "}in { $path }
ai-tool-output-grep-patterns-cancelled = Cancelled grep for the following patterns in { $path }
ai-tool-output-grep-patterns-queued = Grep for the following patterns in { $path }
ai-tool-output-grep-patterns-running = Grepping for the following patterns in { $path }
ai-tool-output-search-files-match = Search for files that match{" "}
ai-tool-output-finding-files-match = Finding files that match{" "}
ai-tool-output-file-patterns-cancelled = Cancelled search for files that match the following patterns in { $path }
ai-tool-output-file-patterns-queued = Find files that match the following patterns in { $path }
ai-tool-output-file-patterns-running = Finding files that match the following patterns in { $path }
ai-tool-output-listing-messages = Listing messages
ai-tool-output-grepping-patterns = Grepping for patterns
ai-tool-output-grepping-patterns-with-query = Grepping for patterns: { $query }
ai-tool-output-reading-messages = Reading { $count } messages

code-review-discard-uncommitted-changes-title = Discard uncommitted changes?
code-review-discard-file-uncommitted-changes-title = Discard all uncommitted changes to file?
code-review-discard-all-changes-title = Discard all changes?
code-review-discard-file-changes-title = Discard all changes to file?
code-review-discard-uncommitted-changes-description = You're about to discard all local changes that haven't been committed.
code-review-discard-file-uncommitted-changes-description = This will restore this file to the last committed version and discard local edits.
code-review-discard-all-changes-description = You're about to discard all committed and uncommitted changes.
code-review-discard-file-main-branch-description = This will restore this file to the main branch version and discard all committed and uncommitted edits.
code-review-discard-file-branch-description = This will reset this file to the { $branch } branch version and discard all committed and uncommitted edits.
code-review-stash-changes = Stash changes
code-review-no-changes-to-commit = No changes to commit
code-review-no-git-actions-available = No git actions available
command-search-out-of-credits-contact-admin = Looks like you're out of credits. Contact a team admin to upgrade for more credits.
command-search-out-of-credits-prefix = Looks like you're out of credits.{" "}
command-search-for-more-credits-suffix = {" "}for more credits.
search-not-visible-to-other-users = Not visible to other users
sharing-invite = Invite
sharing-who-has-access = Who has access
terminal-shared-session-cancel-request = Cancel request
terminal-shared-session-continue-sharing = Continue sharing
settings-import-reset-to-warp-defaults = Reset to Zaplex defaults
settings-import-type-theme = Theme
settings-import-type-theme-with-comma = Theme,
settings-import-type-option-as-meta = Option as Meta
settings-import-type-mouse-scroll-reporting = Mouse/Scroll Reporting
settings-import-type-font = Font
settings-import-type-default-shell = Default Shell
settings-import-type-working-directory = Working Directory
settings-import-type-global-hotkey = Global hotkey
settings-import-type-window-dimensions = Window Dimensions
settings-import-type-copy-on-select = Copy On Select
settings-import-type-window-opacity = Window Opacity
settings-import-type-cursor-blinking = Cursor Blinking
settings-import-one-other-setting = 1 other setting
settings-import-other-settings = { $count } other settings
workflow-argument-editor-helper = Fill out the arguments in this workflow and copy it to run in your terminal session
workflow-add-environment-variables = Add environment variables
workflow-environment-variables = Environment variables
workflow-new-environment-variables = New environment variables
ai-history-completed-successfully = Completed successfully
ai-history-pending = Pending
ai-history-cancelled-by-user = Cancelled by user
ai-block-always-allow = Always allow
ai-cancel-summarization = Cancel summarization
ai-continue-summarization = Continue summarization
ai-dont-show-suggested-code-banners-again = Don't show me suggested code banners again
ai-inline-code-diff-no-file-name = No file name
ai-tool-call-cancelled = Tool call was cancelled
ai-agent-view-open-in-different-pane = Open in different pane
passive-suggestion-feature-or-bug-label = Code a feature or fix a bug in {1}
passive-suggestion-help-feature-or-bug-label = Help me code a feature or fix a bug in {1}
passive-suggestion-implement-feature-or-bug-query = Implement a feature or fix a bug in {1}. Ask me for all the details you need.
passive-suggestion-create-pull-request-query = Help me create a pull request.
passive-suggestion-start-new-project-label = Help me start a new project
passive-suggestion-start-new-project-query = Help me start a new project. Ask me for all the details you need.
passive-suggestion-node-project-label = Help me start a Node.js project
passive-suggestion-node-project-query = Help me start a Node.js project. Ask me for all the details you need.
passive-suggestion-react-app-label = Help me create a new React app
passive-suggestion-react-app-query = Help me create a new React app called {1}. Ask me for all the details you need.
passive-suggestion-next-app-label = Help me create a new Next.js app
passive-suggestion-next-app-query = Help me create a new Next.js app called {1}. Ask me for all the details you need.
passive-suggestion-rust-project-label = Help me start a Rust project for {1}
passive-suggestion-rust-project-query = Help me start a Rust project for {1}. Ask me for all the details you need.
passive-suggestion-poetry-project-label = Help me start a Poetry project for {1}
passive-suggestion-poetry-project-query = Help me start a Poetry project for {1}. Ask me for all the details you need.
passive-suggestion-django-project-label = Help me start a Django project for {1}
passive-suggestion-django-project-query = Help me start a Django project for {1}. Ask me for all the details you need.
passive-suggestion-rails-app-label = Help me start a Rails app for {1}
passive-suggestion-rails-app-query = Help me start a Rails app for {1}. Ask me for all the details you need.
passive-suggestion-gradle-maven-project-label = Help me start a Gradle/Maven project
passive-suggestion-gradle-maven-project-query = Help me start a Gradle/Maven project. Ask me for all the details you need.
passive-suggestion-go-project-label = Help me start a Go project for {1}
passive-suggestion-go-project-query = Help me start a Go project for {1}. Ask me for all the details you need.
passive-suggestion-swift-project-label = Help me start a Swift project
passive-suggestion-swift-project-query = Help me start a Swift project. Ask me for all the details you need.
passive-suggestion-terraform-config-label = Help me start a Terraform configuration
passive-suggestion-terraform-config-query = Help me start a Terraform configuration. Ask me for all the details you need.
passive-suggestion-prisma-setup-label = Help me set up Prisma in this project
passive-suggestion-prisma-setup-query = Help me set up Prisma in this project.
passive-suggestion-install-dependencies-query = Help me install dependencies for {1}.
passive-suggestion-ruby-project-label = Help me set up a new Ruby project
passive-suggestion-ruby-project-query = Help me set up a new Ruby project. Ask me for all the details you need.
passive-suggestion-modelfile-query = Help me set up a Modelfile for {1}.
passive-suggestion-kubernetes-utilization-query = Help me understand resource utilization in my cluster.
passive-suggestion-kubernetes-inspect-query = Help me inspect Kubernetes resources.
passive-suggestion-docker-containers-query = Help me manage running containers.
passive-suggestion-docker-images-query = Help me manage Docker images.
passive-suggestion-docker-compose-label = Help me manage or troubleshoot {1} with Docker Compose
passive-suggestion-docker-compose-query = Help me manage or troubleshoot {1} with Docker Compose.
passive-suggestion-docker-network-query = Help me configure containers to use {1}.
passive-suggestion-vagrant-box-query = Help me set up or customize a Vagrant box {1}.
passive-suggestion-vagrant-up-query = Help me provision my environment or troubleshoot Vagrant startup.
passive-suggestion-grep-search-query = Help me search code across files for {1}.
passive-suggestion-find-search-query = Help me search code across files with {1}.
passive-suggestion-ssh-keygen-query = Walk me through generating an SSH key.

# =============================================================================
# SECTION: remaining-ui-surfaces (Owner: agent-i18n-remaining)
# Files: app/src/workspace, app/src/terminal, app/src/code, app/src/notebooks,
#        app/src/ai, app/src/settings_view, app/src/workflows, app/src/view_components
# =============================================================================

common-update = Update
common-reject = Reject
common-open-link = Open link
common-open-file = Open file
common-open-folder = Open folder
common-name = Name
common-rule = Rule
common-skip-for-now = Skip for now
common-never = Never
common-save-changes = Save changes
common-do-not-show-again = Do not show again
common-refresh = Refresh
common-resource-not-found-or-access-denied = Resource not found or access denied
workspace-close-pinned-tab-title = Close pinned tab?
workspace-close-pinned-tab-body = This tab is pinned so it isn't closed by accident.
workspace-auto-reload = Auto-reload
workspace-add-new-repo = {" "}+ Add new repo
workspace-notification-permission-denied-toast = Zaplex doesn't have permission to send desktop notifications.
workspace-troubleshoot-notifications-link = Troubleshoot notifications
workspace-plan-synced-to-warp-drive-toast = Plan synced to your Zaplex Drive
workspace-remote-control-link-copied-toast = Remote control link copied.
workspace-update-now = Update now
workspace-update-warp = Update Zaplex
workspace-app-out-of-date-needs-update = Your app is out of date and needs to update.
workspace-restart-app-and-update-now = Restart app and update now
workspace-sampling-process-toast = Sampling process for 3 seconds...
workspace-version-deprecation-banner = Your app is out of date and some features may not work as expected. Please update immediately.
workspace-version-deprecation-without-permissions-banner = Some Zaplex features may not work as expected without updating immediately, but Zaplex is unable to perform the update.
workspace-new-version-unable-to-update-banner = A new version is available but Zaplex is unable to perform the update.
workspace-unable-to-launch-new-installed-version = Zaplex was unable to launch the new installed version.
tab-config-session-type = Session type
tab-config-session-terminal = Terminal
tab-config-session-built-in-agent = Built-in agent
tab-config-select-directory = Select directory
tab-config-worktree-requires-git = Select a Git repository to enable worktree support
tab-config-create-worktree = Automatically create a worktree when opening a new tab
tab-config-branch-name-requires-worktree = Enable automatic worktree creation before generating its branch name
tab-config-autogenerate-branch-name = Auto-generate worktree branch name
terminal-copy-error = Copy error
terminal-authenticate-with-github = Authenticate with GitHub
terminal-create-environment = Create an environment
terminal-regenerate-agents-file = Re-generate AGENTS.md file
terminal-view-index-status = View index status
terminal-shared-session-request-edit-access = Request edit access
terminal-create-team = Create team
terminal-zaplexify-without-tmux = Shell integration without tmux
terminal-continue-without-zaplexification = Continue without shell integration
terminal-always-install = Always install
terminal-never-install = Never install
terminal-ssh-report-issue-prefix = We are actively working on improving the stability of SSH in Zaplex. Please consider{" "}
terminal-ssh-report-issue-link = filing an issue
terminal-ssh-report-issue-suffix = {" "}on GitHub so we can better identify the problem.
terminal-ssh-why-need-tmux = Why do I need tmux?
terminal-ssh-file-uploads-title = File Uploads
terminal-ssh-close-upload-session = Close upload session
terminal-ssh-view-upload-session = View upload session
terminal-reveal-secret = Reveal secret
terminal-hide-secret = Hide secret
terminal-copy-secret = Copy secret
terminal-tag-agent-for-assistance = Tag agent for assistance
terminal-save-as-workflow-secrets-tooltip = Blocks containing secrets cannot be saved.
terminal-agent-mode-setup-title = Optimize Zaplex for this codebase?
terminal-agent-mode-setup-description = Unlock smarter, more consistent responses by letting the Agent understand your codebase and generate rules for it. You can also do this at any point by running /init
terminal-agent-mode-setup-optimize = Optimize
terminal-no-active-conversation-to-export = No active conversation to export
terminal-slow-shell-startup-banner-prefix = Seems like your shell is taking a while to start...{"  "}
terminal-more-info = More info
terminal-show-initialization-block = Show initialization block
terminal-shell-process-exited = Shell process exited
terminal-shell-process-could-not-start = Shell process could not start!
terminal-shell-process-exited-prematurely = Shell process exited prematurely!
terminal-shell-premature-subtext = Something went wrong while starting { $shell_detail } with shell integration, causing the process to terminate. The integration script output is displayed here, which may point at a cause.
terminal-file-issue = File issue
notifications-banner-troubleshoot = Troubleshoot
notifications-banner-set-permissions = Set permissions
ai-block-manage-agent-permissions = Manage Agent permissions
agent-zero-state-visit-docs = Visit docs
ai-execution-profile-agent-decides = Agent decides
ai-execution-profile-always-ask = Always ask
ai-execution-profile-ask-on-first-write = Ask on first write
ai-execution-profile-never-ask = Never ask
ai-execution-profile-ask-unless-auto-approve = Ask unless auto-approve
code-accept-and-save = Accept and save
code-hunk-label = Hunk:
code-discard-this-version = Discard this version
code-overwrite = Overwrite
code-review-send-to-agent = Send to Agent
code-review-open-pr = Open PR
code-review-pr-created-toast = PR successfully created.
code-review-comments-sent-to-agent = Comments sent to agent
code-review-could-not-submit-comments = Could not submit comments to the agent
code-review-tooltip-view-changes = View changes
code-review-diffs-local-workspaces-only = Diffs only work for local workspaces.
code-review-diffs-git-repositories-only = Diffs only work for git repositories.
code-review-diffs-wsl-unsupported = Diffs don't currently work in WSL.
code-review-generating-commit-message-placeholder = Generating commit message…
code-review-type-commit-message-placeholder = Type a commit message
code-review-committing-loading = Committing…
code-review-commit-message-label = Commit message
code-review-no-non-outdated-comments-to-send = No non-outdated comments to send
code-review-send-diff-comments-to = Send diff comments to { $label }
code-review-ai-must-be-enabled-to-send-comments = AI must be enabled to send comments to Agent
code-review-agent-code-review-requires-ai-credits = Agent code review requires AI credits
code-review-all-terminals-are-busy = All terminals are busy
code-review-send-diff-comments-to-agent = Send diff comments to Agent
code-failed-to-load-file-toast = Failed to load file.
code-failed-to-save-file-toast = Failed to save file.
code-file-saved-toast = File saved.
notebook-apply-link = Apply link
notebook-sync-conflict-resolution-message = This notebook could not be saved because changes were made while you were editing. Please copy your work and refresh.
notebook-sync-feature-not-available-message = This notebook could not be saved to the server because the feature is temporarily unavailable. The changes are saved locally. Please retry later.
notebook-link-copied-toast = Link copied
settings-share-with-team = Save locally
tooltip-secrets-not-sent-to-warp-server = *Secrets are not sent to Zaplex's server.
editor-voice-limit-hit-toast = You have hit the limit for Voice requests. Your limit will be refreshed as a part of your next cycle.
editor-voice-error-toast = An error occurred while processing your voice input.
ai-copied-branch-name-toast = Copied branch name
workflow-new-enum = New enum
workflow-edit-enum = Edit enum
workflow-enum-variant-placeholder = Variant
workflow-enum-variants = Variants
quit-warning-dont-save = Don't Save
quit-warning-show-running-processes = Show running processes
quit-warning-save-changes-title = Save changes?
cockpit-flow-quick-issue = Draft GitHub issue (freest)
cockpit-flow-pr-review = Review a PR (freest)
cockpit-flow-triage = Triage an issue (freest)
# GitHub flow dialog (analysis, review, confirmation)
cockpit-github-flow-title-default = GitHub workflow
cockpit-palette-kind-account = Account
cockpit-palette-kind-session = Agent session
cockpit-palette-kind-host = Host
cockpit-palette-kind-project = Project
cockpit-palette-host-local = Local host
cockpit-palette-host-connected = Connected host
cockpit-github-flow-title-quick-issue = Draft GitHub issue
cockpit-github-flow-title-pr-review = Review GitHub pull request
cockpit-github-flow-title-triage = Triage GitHub issue
cockpit-github-flow-analyze-with = Analyze with Claude Code (read-only)
cockpit-github-flow-account-automatic = Automatic
cockpit-github-flow-account-usage = { $percent }% usage
cockpit-github-flow-account-busy = busy
cockpit-github-flow-none-selected = No GitHub workflow selected.
cockpit-github-flow-quick-issue-intro = Analyze this repository and draft one issue. No GitHub change is made during analysis.
cockpit-github-flow-analyze-repository = Analyze repository
cockpit-github-flow-loading-targets = Loading GitHub targets…
cockpit-github-flow-choose-issue = Choose an open issue
cockpit-github-flow-choose-pr = Choose an open pull request
cockpit-github-flow-no-open-issues = No open issues in this repository.
cockpit-github-flow-no-open-prs = No open pull requests in this repository.
cockpit-github-flow-analyzing = Analyzing { $target } with { $account }…
cockpit-github-flow-analyzing-read-only = This analysis is read-only; command and file-change approvals are denied.
cockpit-github-flow-summary-title = Title: { $value }
cockpit-github-flow-summary-labels = Labels: { $value }
cockpit-github-flow-summary-labels-none = none
cockpit-github-flow-summary-type = Type: { $value }
cockpit-github-flow-summary-priority = Priority: { $value }
cockpit-github-flow-summary-actionable = Actionable: { $value }
cockpit-github-flow-summary-close-recommended = Close recommended: { $value }
cockpit-github-flow-summary-proposed-comment = Proposed comment:
cockpit-github-flow-summary-decision = Decision: { $value }
cockpit-github-flow-yes = yes
cockpit-github-flow-no = no
cockpit-github-flow-decision-approve = Approve
cockpit-github-flow-decision-comment = Comment
cockpit-github-flow-decision-request-changes = Request changes
cockpit-github-flow-create-issue = Create issue
cockpit-github-flow-post-comment = Post comment
cockpit-github-flow-close-issue = Close issue
cockpit-github-flow-submit-approval = Submit approval
cockpit-github-flow-submit-comment = Submit comment
cockpit-github-flow-request-changes = Request changes
cockpit-github-flow-squash-merge = Squash merge
cockpit-github-flow-confirm-heading = Confirm this exact GitHub change
cockpit-github-flow-running-create-issue = Creating issue…
cockpit-github-flow-running-comment-issue = Posting comment…
cockpit-github-flow-running-close-issue = Closing issue…
cockpit-github-flow-running-submit-review = Submitting review…
cockpit-github-flow-running-merge-pr = Merging pull request…
cockpit-github-flow-notice-completed = Completed: { $message }
cockpit-github-flow-notice-error = GitHub error: { $message }
cockpit-github-flow-operation-completed = GitHub operation completed.
cockpit-github-flow-cancelled = Cancelled — no GitHub change was made.
cockpit-github-flow-close = Close
cockpit-github-flow-retry = Retry
cockpit-github-flow-cancel = Cancel
cockpit-github-flow-confirm = Confirm
cockpit-github-flow-unavailable = This GitHub workflow is unavailable.
cockpit-github-flow-target-unavailable = The GitHub target is unavailable.
cockpit-github-flow-target-mismatch = The analysis target did not match the workflow.
cockpit-github-flow-quick-issue-no-targets = The quick-issue workflow does not load GitHub targets.
cockpit-github-flow-native-build-required = GitHub workflows require the native local-files build.
cockpit-github-flow-selected-account-unavailable = The selected read-only Claude Code account is no longer available.
cockpit-github-flow-no-healthy-account = No healthy installed Claude Code account is available. Read-only GitHub analysis currently requires Claude Code.
cockpit-github-flow-confirmation-mismatch = The confirmation no longer matches the GitHub operation.
cockpit-github-flow-invalid-issue-draft = The analysis did not return a valid issue draft.
cockpit-github-flow-invalid-triage-verdict = The analysis did not return a valid triage verdict.
cockpit-github-flow-invalid-pr-verdict = The analysis did not return a valid pull-request verdict.
cockpit-github-flow-target-changed = GitHub target changed from { $expected } to { $actual }.
cockpit-github-flow-target-number-missing = missing or unexpected GitHub number
cockpit-github-flow-pr-revision = { $target } at { $head } against { $base }
cockpit-github-flow-not-a-worktree = { $path } is not inside a Git worktree.
cockpit-github-flow-git-config-unavailable = The repository’s Git config is unavailable.
cockpit-github-flow-git-config-unreadable = Could not read the Git config: { $error }
cockpit-github-flow-no-origin = The repository has no origin remote.
cockpit-github-flow-origin-not-github = The origin remote is not hosted on GitHub.
cockpit-github-flow-kind-issue = issue
cockpit-github-flow-kind-pr = pull request
cockpit-github-flow-response-too-large = The GitHub { $kind } response exceeded the safe size limit.
cockpit-github-flow-malformed-json = GitHub returned malformed { $kind } JSON: { $error }
cockpit-github-flow-too-many-rows = GitHub returned more than { $limit } { $kind } rows.
cockpit-github-flow-invalid-revision = GitHub returned an invalid pull request revision.
cockpit-github-flow-reanalyze-required = Reanalyze the pull request before submitting a review or merge.
cockpit-github-flow-unverified-revision = unverified revision
cockpit-github-flow-confirm-create-issue = Create issue in { $repository }
cockpit-github-flow-confirm-comment-issue = Comment on issue { $target }
cockpit-github-flow-confirm-close-issue = Close issue { $target }
cockpit-github-flow-confirm-closing-comment = Closing comment:
cockpit-github-flow-confirm-submit-review = Submit review “{ $decision }” on { $target } at { $revision }
cockpit-github-flow-confirm-merge = Squash-merge pull request { $target } at { $revision }
cockpit-github-flow-gh-timed-out = GitHub CLI timed out after { $seconds } seconds.
cockpit-github-flow-gh-stdin-unavailable = GitHub CLI input was unavailable.
cockpit-github-flow-gh-stdout-unavailable = GitHub CLI output was unavailable.
cockpit-github-flow-gh-stderr-unavailable = GitHub CLI error output was unavailable.
cockpit-github-flow-gh-output-too-large = GitHub CLI output exceeded the safe size limit.
cockpit-github-flow-gh-exited = GitHub CLI exited with { $status }.
cockpit-github-flow-codex-unsupported = Read-only GitHub analysis currently requires Claude Code: Codex MCP/apps/plugin isolation is not verified.
cockpit-github-flow-requires-claude-code = Read-only GitHub analysis requires Claude Code.
cockpit-github-flow-cli-not-installed = { $name } is not installed.
cockpit-github-flow-analysis-account-unavailable = The selected analysis account is unavailable.
cockpit-github-flow-analysis-model-ambiguous = The selected account has no unambiguous default analysis model.
cockpit-github-flow-analysis-ended-without-result = The analysis agent ended without a result.
cockpit-github-flow-analysis-idle = The analysis agent was idle for { $minutes } minutes.
cockpit-github-flow-analysis-too-large = The analysis result exceeded the safe size limit.
cockpit-github-flow-analysis-empty = The analysis agent returned an empty result.
cockpit-spawn-card-new-agent = New agent…
cockpit-conductor-title = Hosts
# Sidebar zone headers (spec v3 §S1) — the label is rendered uppercased
cockpit-zone-connections = Connections
cockpit-zone-connections-settings = Open SSH configuration
cockpit-zone-sessions = AI sessions
cockpit-zone-accounts = AI accounts
cockpit-tree-session-untitled = Terminal
cockpit-conductor-empty = No AI sessions yet
cockpit-tt-favorite-add = Add to favorites
cockpit-tt-favorite-remove = Remove from favorites
cockpit-tt-manage-host = Manage host
cockpit-host-action-agent = Open agent
cockpit-host-action-files = Open files
cockpit-tt-review = Review changes
cockpit-host-no-agents = No AI sessions on this host
cockpit-host-no-local-agents = No local AI sessions
cockpit-host-inventory-pending = Loading AI sessions…
cockpit-host-inventory-unsupported = Update the host service to list AI sessions
cockpit-host-inventory-unavailable = AI sessions are temporarily unavailable
cockpit-host-inventory-timed-out = The host takes too long to list AI sessions
cockpit-host-removed = removed from Connections
cockpit-host-unverified = Connections registry unavailable
cockpit-conductor-rest-show-both = { $running } running · { $idle } idle — show
cockpit-conductor-rest-show-running = { $running } running — show
cockpit-conductor-rest-show-idle = { $idle } idle — show
cockpit-conductor-rest-hide-both = { $running } running · { $idle } idle — hide
cockpit-conductor-rest-hide-running = { $running } running — hide
cockpit-conductor-rest-hide-idle = { $idle } idle — hide

# Spawn card ("New Agent")
cockpit-spawn-card-title = New agent
cockpit-spawn-card-subtitle = Pick exactly what starts — model and thinking-effort are the launch.
cockpit-spawn-card-agent = Agent
cockpit-spawn-card-mode = Run mode
cockpit-spawn-card-mode-ordinary = Standard
cockpit-spawn-card-mode-managed = Managed
cockpit-spawn-card-mode-remote-control = Claude Remote Control
cockpit-spawn-card-managed-unavailable = Managed unavailable on this host
cockpit-spawn-card-settings = Settings
cockpit-spawn-card-managed-provider-defaults = Uses provider defaults; model, effort and prompt are not applied
cockpit-spawn-card-no-cli = No agent CLI installed — install Claude Code, Codex, or Antigravity
cockpit-spawn-card-model = Model
cockpit-spawn-card-effort = Effort
cockpit-spawn-card-effort-tracked = Effort (tracked)
cockpit-spawn-card-account = Account
cockpit-spawn-card-cli-default = CLI default
cockpit-spawn-card-cli-default-login = CLI default login
cockpit-spawn-card-remote-login = Runs under { $host }'s own CLI login (no local account routing)
cockpit-spawn-card-freest = Freest
cockpit-spawn-card-freest-named = Freest — { $label }
cockpit-spawn-card-host = Host
cockpit-spawn-card-host-local = Local
cockpit-spawn-card-directory = Directory
cockpit-spawn-card-directory-on = Directory (on { $host })
cockpit-spawn-card-dir-host-home = { $host } home
cockpit-spawn-card-browse = Browse…
cockpit-spawn-card-choose-folder = Choose folder…
cockpit-spawn-card-dir-default = Default (home)
cockpit-spawn-card-launching = Launching: { $summary }
cockpit-spawn-card-launch = Launch { $agent }
cockpit-spawn-card-launch-plain = Launch
cockpit-spawn-card-cancel = Cancel
cockpit-spawn-card-sum-host-account = host account
cockpit-spawn-card-sum-freest = freest
cockpit-spawn-card-sum-account-pending-host = account pending host selection
cockpit-spawn-card-sum-account-not-selected = account not selected
cockpit-spawn-card-sum-account-unavailable = account no longer available
cockpit-spawn-card-sum-choose-host = choose host
cockpit-spawn-card-sum-directory-pending-host = directory pending host selection
cockpit-spawn-card-sum-host = host
cockpit-spawn-card-sum-context-million = { $count }M ctx
cockpit-spawn-card-sum-context-thousand = { $count }k ctx
cockpit-spawn-card-sum-local = local
cockpit-spawn-card-sum-remote = remote
cockpit-spawn-card-sum-host-home = { $host } home
cockpit-spawn-card-sum-default = default (home)
workspace-favorites-header = Favorites
workspace-favorites-empty = No favorite hosts yet — ★ a host in the sidebar
workspace-favorites-store-protected = Favorites could not be read or saved — changes are disabled to protect the existing file
workspace-favorites-add-header = Add to favorites
workspace-favorite-unavailable = host no longer exists — this favorite cannot be started
workspace-favorite-more-actions = More actions for { $host }
workspace-favorite-manage-host-missing = This host no longer exists. Remove it from Favorites.
workspace-host-registry-unavailable = Connections could not be read. Try again.
workspace-favorite-manage-host-error = Host settings couldn't be opened. Try again.

# Cockpit — session table (spec v3 §4.3)
cockpit-table-empty = No sessions match this filter.
cockpit-table-empty-account = No sessions on this account yet.
cockpit-table-host-local = this machine
cockpit-table-col-session = Session
cockpit-table-col-worktree = Worktree
cockpit-table-col-host = Host
cockpit-table-col-model = Model
cockpit-table-col-context = Context
cockpit-table-col-status = Status
cockpit-table-col-last = Last
cockpit-table-filter-all = All
cockpit-table-filter-waiting = Waiting
cockpit-table-filter-active = Active
cockpit-table-filter-idle = Idle
cockpit-table-state-waiting = waiting
cockpit-table-state-working = working
cockpit-table-state-idle = idle
cockpit-account-gone = This account is no longer discoverable — signed out, or its config directory is gone.
cockpit-menu-adopt = Open session
cockpit-menu-fork = Fork
cockpit-menu-fork-worktree = Fork into new worktree
cockpit-menu-transcript = History
cockpit-menu-review = Review
cockpit-menu-restart = Restart
cockpit-menu-rename-session = Rename
cockpit-menu-cleanup-stale = Clean up stale entry
cockpit-menu-stop = Stop
cockpit-menu-kill = Kill
cockpit-menu-commit = Commit changes
cockpit-menu-pr = Open pull request
cockpit-session-rename-title = Rename session
cockpit-session-rename-current = Current name: { $name }
cockpit-session-rename-current-empty = This session currently has no name.
cockpit-session-rename-placeholder = Session name
cockpit-session-rename-confirm = Rename
cockpit-session-rename-invalid = Enter a non-empty name of at most 80 bytes without control characters.
cockpit-session-cleanup-title = Clean up stale Claude entry?
cockpit-session-cleanup-body = Removes only the proven-stale registry entry for “{ $session }”. Its history remains available.
cockpit-session-cleanup-confirm = Clean up
keybinding-desc-workspace-stop-all-agents = Stop all running agents
cockpit-spawn-card-new-agent-on-host = New agent on { $host }
cockpit-spawn-card-auto = auto
cockpit-spawn-card-change = Change
cockpit-spawn-card-account-count = { $count } accounts
cockpit-spawn-card-all-accounts = All suitable
cockpit-spawn-card-discovering-accounts = Discovering host accounts…
cockpit-spawn-card-select-account = Select an account
cockpit-spawn-card-recent-folders = Recent folders
cockpit-spawn-card-folder-unavailable = unavailable
cockpit-spawn-card-folder-checking = checking
cockpit-spawn-card-folder-verify = verify
cockpit-spawn-card-retry-failed = Retry failed
cockpit-spawn-card-filter-folders = Filter folders…
cockpit-spawn-card-account-inventory-unsupported = This host returned an unsupported AI-account inventory version.
cockpit-spawn-card-account-unavailable = Selected account is no longer available
cockpit-spawn-card-apply-dir-for-models = Apply the selected directory to discover models.
cockpit-spawn-card-choose-host-first = Choose a host first.
cockpit-spawn-card-choose-host-for-directory = Choose a host before selecting a directory.
cockpit-spawn-card-choose-host-for-models = Choose a host to discover models.
cockpit-spawn-card-discovering-models = Discovering models…
cockpit-spawn-card-executable-unavailable = { $agent } executable is no longer available
cockpit-spawn-card-host-fallback = the host
cockpit-spawn-card-model-cli-incompatible = { $agent } on { $host } is incompatible. Update the CLI to discover models.
cockpit-spawn-card-model-discovery-failed = Model discovery failed for { $agent } on { $host }: { $detail }
cockpit-spawn-card-model-host-unavailable = { $host } is offline or unreachable. Reconnect it to discover models.
cockpit-spawn-card-model-host-update = Update and reconnect this host to discover models for the selected account
cockpit-spawn-card-model-native-required = Subscription-agent model discovery requires the native app
cockpit-spawn-card-remote-dir-invalid-utf8 = The selected remote directory is not valid UTF-8
cockpit-spawn-card-requested-host-unavailable = The requested host is unavailable. Choose a host explicitly.
cockpit-spawn-card-use-directory = Use directory
cockpit-spawn-card-web-app = Web app
cockpit-spawn-card-model-cli-version-missing = The remote host did not report its CLI version
cockpit-spawn-card-model-discovery-version-unsupported = The remote host returned an unsupported model-discovery version
cockpit-spawn-card-no-models = the CLI reported no available models
cockpit-spawn-card-no-common-models = the selected accounts do not share an available model
cockpit-spawn-card-batch-route-changed = The selected launch route changed. Review the preview and retry.
cockpit-spawn-card-batch-local-directory-unavailable = The launch directory “{ $path }” is unavailable.
cockpit-spawn-card-batch-connect-host = Connect this host before launching into its directory.
cockpit-spawn-card-batch-remote-directory-unavailable = The remote launch directory “{ $path }” is unavailable.
cockpit-spawn-card-batch-native-required = Remote launches require the native app.
cockpit-account-rename = Rename this account
cockpit-account-alias-write-error = Could not save the account name: { $error }
file-manager-unknown-host = Cannot open the file manager: this pane's host could not be identified, and browsing this machine instead would show the wrong files.
file-manager-shell-directory-deferred = The shell will change to { $path } as soon as it is ready and idle.
file-manager-shell-directory-not-applied = The shell stays in its directory: { $path } from the file manager could not be safely applied to this shell.
sftp-file-manager-title = File manager
cockpit-table-search-placeholder = Filter sessions…
cockpit-meter-5h = 5h
cockpit-meter-week = wk
cockpit-duration-minutes = { $minutes }m
cockpit-duration-hours = { $hours }h
cockpit-duration-days = { $days }d
cockpit-duration-hours-minutes = { $hours }h{ $minutes }m
cockpit-duration-days-hours = { $days }d{ $hours }h
cockpit-age-now = now
cockpit-reset-resetting = resetting
fm-col-name = Name
fm-col-size = Size
fm-col-modified = Modified
fm-search-placeholder = Filter files…
fm-rename-placeholder = New name
fm-folder-name-placeholder = Folder name
fm-key-view = Details
fm-key-view-tooltip = Show file metadata
fm-key-edit = Edit
fm-key-rename = Rename
fm-key-copy = Copy
fm-key-move = Move
fm-key-mkdir = Folder
fm-key-delete = Delete
fm-key-terminal = Terminal
fm-empty-folder = This folder is empty
fm-selection-status = { $items } marked · { $size }
fm-selection-status-with-folders = { $items } marked · { $size } excl. folders
fm-selection-status-folders-only = { $items } marked · folder size not computed
fm-count-folders = { $count ->
    [one] { $count } folder
   *[other] { $count } folders
}
fm-count-files = { $count ->
    [one] { $count } file
   *[other] { $count } files
}
fm-count-folders-and-files = { $folders } · { $files }
fm-tt-hidden = Show hidden files

# ── T2.4: file-manager dialogs, transfer, status/toasts, SSH manager, connect ──
fm-verb-move = Move
fm-verb-copy = Copy
fm-dlg-cancel = Cancel
fm-dlg-crossconn-title = { $verb } — { $count } file(s) already exist
fm-dlg-crossconn-body-one = 1 file already exists on the destination. Overwrite it, or skip it?
fm-dlg-crossconn-body-many = { $count } files already exist on the destination. Overwrite them, or skip them?
fm-dlg-overwrite = Overwrite
fm-dlg-skip = Skip
fm-dlg-conflict-title = { $verb } — target exists
fm-dlg-conflict-body-remaining = "{ $name }" already exists in the destination. Overwrite it? ({ $remaining } conflicts remaining)
fm-dlg-conflict-body = "{ $name }" already exists in the destination. Overwrite it?
fm-dlg-overwrite-all = Overwrite all
fm-dlg-skip-all = Skip all
fm-dlg-rename-copy = Keep both
fm-dlg-newer-only = Replace if newer
fm-dlg-rename-copy-all = Keep both for all
fm-dlg-newer-only-all = Replace newer for all
fm-dlg-picker-title = { $verb } to which panel?
fm-dlg-picker-body = Choose the destination:
fm-dlg-picker-title-target = Transfer destination
fm-dlg-picker-this-tab = This tab
fm-dlg-picker-other-tabs = Other tabs
fm-dlg-picker-source-one = "{ $name }" from { $source }
fm-dlg-picker-source-many = { $count } items from { $source }
fm-dlg-delete-body-one = Are you sure you want to delete "{ $name }"? This action cannot be undone.
fm-dlg-delete-body-one-folder = Are you sure you want to delete the folder "{ $name }" and everything in it? This action cannot be undone.
fm-dlg-delete-body-files = Are you sure you want to delete { $files }? This action cannot be undone.
fm-dlg-delete-body-folders = Are you sure you want to delete { $folders } including their contents? This action cannot be undone.
fm-dlg-delete-body-mixed = Are you sure you want to delete { $folders } (including contents) and { $files }? This action cannot be undone.
fm-dlg-delete-title = Confirm Delete
fm-dlg-delete = Delete
fm-dlg-rename-title = Rename
fm-dlg-rename-hint = Current name: { $name }
fm-dlg-confirm = Confirm
fm-dlg-newfolder-title = New Folder
fm-dlg-create = Create
fm-dlg-details-title = File Details
fm-dlg-type-file = File
fm-dlg-type-dir = Directory
fm-dlg-type-symlink = Symbolic Link
fm-dlg-type-other = Other
fm-dlg-detail-type = Type
fm-dlg-detail-size = Size
fm-dlg-detail-modified = Modified
fm-dlg-detail-permissions = Permissions
fm-dlg-detail-path = Path
fm-dlg-move-body = Move "{ $name }" to { $target }
fm-dlg-move-title = Move File
fm-dlg-overwrite-upload-body = Remote file { $name } already exists. Overwrite?
fm-dlg-overwrite-download-body = Target file { $name } already exists. Overwrite?
fm-dlg-overwrite-title = Confirm Overwrite
fm-dlg-host-key-title = Verify Server Identity
fm-dlg-host-key-body = The { $key_type } key for { $host }:{ $port } is not trusted yet. Verify this SHA256 fingerprint before continuing: { $fingerprint }
fm-dlg-host-key-confirm = Trust and connect
fm-dlg-host-key-changed-title = Server Identity Changed
fm-dlg-host-key-changed-body = The stored identity for { $host }:{ $port } no longer matches its { $key_type } key. This can indicate an attack or a reinstalled server. Verify the new SHA256 fingerprint through a trusted channel before replacing the stored key: { $fingerprint }
fm-dlg-host-key-changed-confirm = Replace key and connect
fm-dlg-close-transfer-title = Close Transfer Panel
fm-dlg-close-transfer-body = There are active transfer tasks. Closing will cancel all transfers and clear the records. Are you sure?
fm-dlg-close = Close
fm-transfer-waiting = Waiting
fm-transfer-inprogress = Transferring
fm-transfer-verifying = Verifying
fm-transfer-finalizing = Finalizing
fm-transfer-paused = Paused
fm-transfer-cancelling = Cancelling
fm-transfer-pause = Pause
fm-transfer-resume = Resume
fm-transfer-eta = ETA { $seconds }s
fm-transfer-retry-cleanup = Retry cleanup
fm-transfer-recovery-path = Recovery retained at { $path }
fm-transfer-recovery-complete = Retained transfer cleanup completed.
fm-transfer-recovery-started = Retained transfer cleanup started.
fm-transfer-recovery-failed = Retained transfer cleanup failed: { $err }
fm-transfer-completed = Completed
fm-transfer-skipped = Skipped
fm-transfer-partial = Partially completed: { $published } published ({ $transferred } files), { $skipped } skipped
fm-transfer-partial-source-kept = Partially completed: { $published } published ({ $transferred } files), { $skipped } skipped; source kept
fm-transfer-completed-cleanup-required = Destination complete, cleanup required
fm-transfer-completed-source-restored = Destination complete, source restored
fm-transfer-failed = Failed
fm-transfer-cancelled = Cancelled
fm-transfer-title = Transfers ({ $count })
fm-status-connecting = Connecting…
fm-status-disconnected = Disconnected
fm-status-loading = Loading…
fm-status-connection-cancelled = Connection cancelled
fm-status-server-config-not-found = Server configuration not found
fm-toast-sftp-channel-failed = Failed to create SFTP channel: { $err }
fm-toast-server-config-read-failed = Failed to read server configuration.
fm-toast-not-connected-server = Not connected to server
fm-toast-not-connected = Not connected.
fm-toast-other-pane-disconnected = The other pane is no longer connected.
fm-toast-list-dir-failed = Failed to list directory: { $err }
fm-toast-symlink-target-unresolved = Link target could not be resolved.
fm-toast-unsupported-file-type = This file type cannot be opened safely.
fm-toast-nothing-to-move = Nothing selected to move.
fm-toast-nothing-to-copy = Nothing selected to copy.
fm-toast-open-second-pane-move = Open a second file-manager pane to move into it.
fm-toast-open-second-pane-copy = Open a second file-manager pane to copy into it.
fm-toast-no-target-pane = No other file-manager pane is open.
fm-toast-relayed = Relayed { $name }.
fm-toast-relay-failed = Relay of { $name } failed: { $err }
fm-toast-relay-cancelled = Relay of { $name } was cancelled.
fm-toast-relaying-move = Relaying { $count } item(s) to { $target } (move via this machine)…
fm-toast-relaying-copy = Relaying { $count } item(s) to { $target } (copy via this machine)…
fm-toast-same-folder-move = Source and destination are the same folder — nothing to move.
fm-toast-same-folder-copy = Source and destination are the same folder — nothing to copy.
fm-summary-moved = { $count } moved
fm-summary-copied = { $count } copied
fm-summary-queued = { $count } transfers queued
fm-summary-skipped = { $count } skipped
fm-summary-failed = { $count } failed
fm-summary-to-target = { $parts } → { $target }
fm-toast-files-move-started = { $count } file move(s) started
fm-toast-files-copy-started = { $count } file copy(ies) started
fm-toast-folders-move-started = { $count } folder move(s) started
fm-toast-folders-copy-started = { $count } folder copy(ies) started
fm-toast-nothing-to-move-target = Nothing to move → { $target }
fm-toast-nothing-to-copy-target = Nothing to copy → { $target }
fm-toast-skipped-existing = Skipped { $count } existing item(s) → { $target }
fm-toast-partial = Partially completed: { $published } published ({ $transferred } files), { $skipped } skipped
fm-toast-partial-source-kept = Partially completed: { $published } published ({ $transferred } files), { $skipped } skipped; source kept
fm-toast-overwriting-move = Overwriting { $count } existing item(s) (move) → { $target }
fm-toast-overwriting-copy = Overwriting { $count } existing item(s) (copy) → { $target }
fm-toast-dir-nothing-to-transfer = { $label }: nothing to transfer
fm-toast-dir-nothing-to-transfer-existing = { $label }: nothing to transfer ({ $count } already exist)
fm-toast-dir-files-started = { $label }: { $count } file(s) started
fm-toast-dir-files-started-skipped = { $label }: { $count } file(s) started, { $skipped } skipped (exist)
fm-toast-dir-prepare-failed = { $label }: couldn't prepare the transfer: { $err }
fm-toast-dir-prepare-cancelled = { $label }: preparation was cancelled
fm-toast-move-source-kept = { $label }: source kept — some files didn't transfer, so the move is incomplete.
fm-toast-moved = Moved { $label }.
fm-toast-copied = Copied { $label }.
fm-toast-copied-source-remove-failed = Copied { $label } but couldn't remove the source: { $err }
fm-toast-copied-source-delete-failed = Copied, but removing the source failed: { $err }
fm-toast-transfer-failed = Transfer failed: { $err }
fm-toast-delete-failed = Delete failed: { $err }
fm-toast-invalid-filename-chars = Filename contains invalid characters
fm-toast-upload-failed = Upload failed: { $err }
fm-toast-upload-failed-not-connected = Upload failed: not connected to server
fm-toast-download-failed = Download failed: { $err }
fm-toast-download-failed-not-connected = Download failed: not connected to server
fm-toast-name-empty = Name cannot be empty
fm-toast-name-invalid-separators = Invalid name: cannot contain path separators
fm-toast-rename-failed = Rename failed: { $err }
fm-toast-folder-name-empty = Folder name cannot be empty
fm-toast-create-folder-failed = Create folder failed: { $err }
fm-toast-invalid-target-path = Invalid target path
fm-toast-move-failed = Move failed: { $err }
fm-error-connection = The connection was interrupted.
fm-error-operation = The file operation could not be completed.
fm-error-secure-transfer-required = Reconnect this server before making secure file changes.
fm-error-local-io = The local file could not be read or written.
fm-error-credentials = The server credentials are missing or unavailable.
fm-error-unknown-host-key = The server identity needs your confirmation.
fm-error-host-key-mismatch = The server identity changed. The connection was blocked.
fm-error-authentication = The server rejected the credentials.
fm-error-transport = The SSH connection could not be established.
fm-error-cancelled = The transfer was cancelled.
fm-error-committed = The destination was saved, but final confirmation failed.
fm-error-not-found = The requested file or folder no longer exists.
fm-error-recovery-required = The operation needs recovery before it can continue safely.
fm-pickbar-label = Pick a launch directory — { $path }
fm-pickbar-use = Use this folder
fm-drag-hint = Drag files to upload
fm-target-footer = Destination: { $target }
fm-target-footer-choose = Choose destination
fm-target-pane-ref = { $label } · pane { $pane }
ssh-server-title = SSH server
ssh-onekey-missing = OneKey credential is missing
ssh-keychain-error = keychain: { $err }
ssh-test-reachable = Server reachable – latency: { $latency }
ssh-test-online = Online – latency: { $latency }
ssh-test-unknown-error = Unknown error
ssh-test-error-timeout = The server did not respond in time
ssh-test-error-name-resolution = The server name could not be resolved
ssh-test-error-refused = The server refused the connection
ssh-test-error-authentication = Authentication failed
ssh-test-error-network = The network route to the server is unavailable
ssh-test-error-host-key = The server identity could not be verified safely
ssh-test-error-client = The local SSH client could not run
ssh-test-error-other = The SSH connection failed
connect-host-key-confirm-title = Confirm SSH server identity?
connect-host-key-confirm-info = { $host }:{ $port } presented the host-key fingerprint { $fingerprint }. Confirm only if this matches the server you intended to connect to.
connect-host-key-cancelled = Persistent connection to { $host } was cancelled because its server identity was not confirmed.
connect-host-key-save-failed = Couldn't save the confirmed server identity for { $host }: { $error }
connect-host-key-changed = The SSH host key for { $host } changed. The connection was blocked.
connect-progress-starting = Connecting to { $host } — starting your persistent session…
connect-progress-setup-complete = Setup complete — starting your persistent session…
connect-progress-setup-failed = Setup failed: { $error } — opened a standard SSH session in a new tab.
connect-fallback-daemon-missing = Persistent session unavailable on { $host }: the zaplex daemon isn't installed there and no install source is available. Opened a standard SSH session instead — a disconnect will lose open work.
connect-fallback-daemon-failed = Couldn't start a persistent session on { $host } ({ $error }). Opened a standard SSH session instead — a disconnect will lose open work.
connect-fallback-install-failed = Couldn't install the Zaplex session daemon on { $host } ({ $error }). Opened a standard SSH session instead — a disconnect will lose open work.
connect-fallback-handshake-failed = Couldn't start the persistent-session daemon on { $host } (handshake failed — often a daemon of a different zaplex version). Opened a standard SSH session instead — a disconnect will lose open work.

workspace-left-panel-ssh-manager-sessions-expand = Show sessions

workspace-left-panel-ssh-manager-sessions-collapse = Hide sessions

ai-footer-subscription-target-unavailable = The selected agent target is no longer available. Check the agent, account and installation, then retry.

workspace-left-panel-ssh-manager-sessions-confirm-host-key = Connect to this host and confirm the SSH key for { $host }:{ $port } ({ $fingerprint }) first.


ai-footer-subscription-target-changed = This session's execution target has changed. Restore the previous target or start a new conversation.

# =============================================================================
# SECTION: menu accessibility
# =============================================================================
menu-a11y-item-selected = { $item } Selected
menu-a11y-submenu-expanded-label = { $item } Expanded
menu-a11y-select-instructions = Press the up key or the down key to select a menu item
menu-a11y-select-submenu-instructions = Press the up key or the down key to select a menu item. Press the right key to open the submenu
menu-a11y-submenu-expanded = Submenu Expanded
menu-a11y-open-submenu-instructions = Press the right key to open the selected submenu
menu-a11y-submenu-closed = Submenu Closed
menu-a11y-close-submenu-instructions = Removing focus from a submenu will close the submenu
menu-a11y-submenu-escape-instructions = Press the escape key again to close the menu
menu-a11y-menu-closed = Menu Closed
menu-a11y-menu-escape-instructions = Press the escape key to close the menu
menu-a11y-action-selected = Action Selected
menu-a11y-action-instructions = Press the enter key to execute the selected menu item action

# =============================================================================
# SECTION: workspace remote routing
# =============================================================================
workspace-remote-pty-already-open = This remote PTY is already open, but its existing tab could not be focused.
workspace-remote-fallback-split-target-changed = Remote fallback was cancelled because its original split target changed.
workspace-split-target-changed = The split was not opened because its pane moved or closed.
workspace-split-host-already-connecting = { $host } is already connecting. Open the split again once it is connected.
workspace-split-agent-single-launch = A split holds exactly one agent. Choose a single account.
workspace-launch-more-hosts = More hosts
workspace-launch-host-not-found = Couldn't find host '{ $host }' to launch { $agent } on.
workspace-remote-agent-route-validation-unavailable = The daemon cannot validate this agent-to-PTY route.
workspace-remote-daemon-connection-unavailable = The daemon connection is unavailable; refresh Agent Sessions.
workspace-remote-pty-agent-changed = This PTY's foreground agent changed. Refresh Agent Sessions before attaching again.
workspace-remote-session-generation-missing = The selected remote session has no verifiable generation.
workspace-remote-daemon-route-disconnected = The selected daemon route is no longer connected.
workspace-remote-daemon-route-ambiguous = The selected daemon route is ambiguous; refresh the session list.
terminal-daemon-restore-host-identity-mismatch = Could not restore session: daemon identity mismatch.
terminal-daemon-attach-pty-identity-mismatch = Could not re-attach session: daemon PTY identity mismatch.
terminal-daemon-open-failed = Could not start session: { $detail }
terminal-daemon-open-ack-unknown-upgrade-required = The host could not confirm whether this session was opened safely. Update the host daemon and reconnect; the session will not be retried automatically.
terminal-daemon-managed-open-unconfirmed = The remote open result could not be confirmed safely.
terminal-daemon-managed-launch-failed = The managed agent could not be started safely.
terminal-daemon-managed-account-route-unsupported = This host does not support verified remote account routing. Update it and reconnect.
terminal-daemon-managed-host-unsupported = This host does not support verified managed agents. Update it and reconnect.
terminal-daemon-managed-route-incomplete = Select an exact remote account and project before starting a managed agent.
terminal-daemon-managed-open-rejected = The host rejected the managed agent launch.
terminal-daemon-managed-connection-failed = The managed agent connection could not be established.
terminal-daemon-managed-claim-conflict = This managed agent is already open in another pane.
terminal-daemon-managed-claim-unavailable = The remote session could not be claimed safely. Retry from the original host action.
terminal-daemon-managed-generation-invalid = The host returned an unverifiable managed session identity.
terminal-daemon-startup-ack-unconfirmed = The requested startup command could not be confirmed after { $attempts } attempts and will not be retried automatically.
terminal-daemon-attach-identity-invalid = Could not re-attach session: the saved remote PTY identity is invalid.
terminal-daemon-multiplexer-nested = This session is running inside { $detail } (auto-attached by the host's login profile). Zaplex already keeps this session alive natively, so two persistence layers are nested.
terminal-daemon-attach-generation-invalid = Could not re-attach session: the daemon returned an invalid PTY generation.
terminal-daemon-attach-agent-routing-unsupported = Could not re-attach agent: the host does not support validated agent routing.
terminal-daemon-attach-failed-summary = Could not reconnect to the remote session.
terminal-daemon-attach-held-exhausted = The remote session is still held by an earlier connection that has not signed off yet. Try again in a few minutes.
terminal-daemon-attach-retrying = Reconnecting to the remote session… (attempt { $attempt }/{ $total })
terminal-daemon-attach-taken-over = This session is now open in another window or on another device. Reconnect to bring it back here.
terminal-daemon-attach-generation-mismatch = Could not re-attach session: daemon generation mismatch.
terminal-daemon-scrollback-truncated = Scrollback was truncated during a long disconnect.
terminal-daemon-final-output-truncated = Some final session output was truncated before the exit notification.
terminal-daemon-reconnected = Reconnected to { $host } — session restored, nothing lost.
terminal-daemon-reattached = Re-attached to your running session on { $host } — right where you left off.
terminal-daemon-restored-truncated = Reconnected to { $host } — session restored; older scrollback was truncated.
terminal-daemon-connection-failed = Connection failed ({ $phase }): { $detail }
terminal-daemon-connection-phase-connect = connecting
terminal-daemon-connection-phase-handshake = handshake
terminal-daemon-persistent-session-active = Persistent session on { $host } active. Disconnects won't lose your work.
terminal-daemon-session-ended-with-code = Session ended (exit code { $code }).
terminal-daemon-session-ended = Session ended.
terminal-daemon-connection-lost = Connection to { $host } was lost. Your persistent session may still be running there — reopen the host to reattach.
terminal-daemon-startup-helper-upgrade-required = This host needs a newer Zaplex helper before it can start the requested command safely. Update the host helper and reconnect.
terminal-daemon-startup-command-rejected = The requested startup command was not accepted and remains pending. Reconnect after the session helper recovers to retry it safely.
terminal-daemon-startup-ack-invalid = The host returned an invalid startup confirmation; the requested command remains pending.
terminal-remote-session-label = Remote session
workspace-managed-launch-provider-defaults-required = Managed launches use the remote account route and provider defaults.
workspace-managed-launch-remote-host-required = Managed agents are available only on a connected remote host.
workspace-managed-launch-project-required = Choose an absolute project directory for this host.
workspace-managed-launch-account-required = Choose an account discovered on this host before starting a managed agent.
workspace-managed-launch-provider-unsupported = This provider has no managed entrypoint.
workspace-managed-launch-account-provider-mismatch = The selected account belongs to another provider.
workspace-managed-launch-identity-missing = The managed launch identity is missing. Retry from the spawn card.
workspace-managed-launch-claude-required = Claude Remote Control requires Claude.
workspace-managed-launch-host-not-found = The host “{ $host }” is no longer available.
workspace-managed-launch-daemon-route-failed = The managed daemon route could not be opened.
workspace-managed-launch-identity-changed = The managed launch identity changed before acknowledgement.
workspace-managed-launch-tracking-failed = The managed launch could not be tracked safely.
workspace-managed-launch-host-unsupported = Managed agents require a connected, up-to-date persistent host.
workspace-managed-launch-credential-resolution-failed = The SSH credential could not be resolved: { $detail }
workspace-managed-launch-headless-auth-required = Managed agents require headless key authentication.
workspace-managed-launch-native-required = Managed agents require the native daemon transport.
workspace-managed-launch-ack-mismatch = The managed launch acknowledgement did not match { $launch_id }.
workspace-remote-account-preflight-failed = The remote account session on { $host } could not start: { $detail }
workspace-managed-launch-preflight-failed = The managed agent on { $host } could not start: { $detail }
workspace-remote-account-install-failed = The remote account session on { $host } could not install the required session service: { $detail }
workspace-managed-launch-install-failed = The managed agent on { $host } could not install the required session service: { $detail }
workspace-remote-account-connection-failed = The remote account session on { $host } could not connect: { $detail }
workspace-managed-launch-connection-failed = The managed agent on { $host } could not connect: { $detail }
workspace-remote-account-handshake-failed = The remote account session on { $host } could not initialize the session service: { $detail }
workspace-managed-launch-handshake-failed = The managed agent on { $host } could not initialize the session service: { $detail }
workspace-remote-account-readiness-failed = The remote account session on { $host } ended before it became ready.
workspace-managed-launch-readiness-failed = The managed agent on { $host } ended before it became ready.
workspace-remote-routed-split-target-changed = The remote account or managed session could not resume because its original split target changed.

# Persistence initialization must succeed before the workspace can open.
persistence-startup-error-title = Zaplex could not open its saved data
persistence-startup-error-detail = Startup was stopped to prevent working without saving. Your existing database and migration files have been kept. Close any other Zaplex instance, resolve the error below, then restart Zaplex.

    { $error }
persistence-startup-error-migration-locked = Another Zaplex instance is opening the same saved data, so this start was stopped. Wait until the other instance has finished starting, or quit it, then start Zaplex again.

    { $error }
persistence-startup-error-legacy-database-locked = Zaplex could not take over the data of an earlier version from { $path } because another app is still using it, for example an earlier version of Zap or Zaplex. Quit that app, then start Zaplex again; the transfer then continues automatically. The file and your current data are unchanged.

    { $error }
persistence-startup-error-legacy-database-copy-failed = Zaplex could not take over the data of an earlier version from { $path }. The file and your current data are unchanged. Resolve the error below, for example by freeing disk space or allowing access to the folder, then start Zaplex again. If the file is damaged, move it to another folder: Zaplex then starts without this data and leaves the file untouched.

    { $error }
persistence-startup-error-close = Close Zaplex

workspace-left-panel-ssh-manager-collapse-all = Collapse all folders
workspace-left-panel-ssh-manager-expand-all = Expand all folders
workspace-left-panel-ssh-manager-connect-sessions = Set up connection

workspace-agent-terminal-unavailable = The agent could not start in this terminal. Open a new terminal and try again.
workspace-agent-remote-route-unavailable = The selected agent account could not be reached. Reconnect the host and try starting again.
navigation-button-recommended = Recommended

# Agent guardrails (kill / stop all)
guardrail-kill-title = End “{ $agent }”?
guardrail-kill-body = The process ends immediately. Unsaved work in the agent's current step is lost.
guardrail-kill-body-in-project = The process in { $project } ends immediately. Unsaved work in the agent's current step is lost.
guardrail-kill-confirm = End agent
guardrail-stop-all-title = { $count ->
    [one] Stop { $count } agent?
   *[other] Stop all { $count } agents?
}
guardrail-stop-all-body = Every running agent receives an interrupt (Ctrl-C), the same graceful stop as pausing a single row.
guardrail-stop-all-confirm = Stop all
guardrail-toast-unsignalable = “{ $agent }” has no verified running process (already ended?), so there is nothing to stop.
guardrail-toast-interrupt-sent = Interrupted “{ $agent }”.
guardrail-toast-killed = Ended “{ $agent }”.
guardrail-toast-interrupt-failed = Could not interrupt “{ $agent }”: { $error }
guardrail-toast-kill-failed = Could not end “{ $agent }”: { $error }
guardrail-toast-no-remote-connection = “{ $agent }” runs on { $host }, which is not connected right now. Open a tab on that host and try again.
guardrail-toast-remote-unsupported = “{ $agent }” runs on { $host }, whose daemon is too old for this action. Update the Zaplex daemon there and try again.
guardrail-toast-stop-all-done = { $count ->
    [one] Stopped { $count } agent.
   *[other] Stopped { $count } agents.
}
guardrail-toast-stop-all-partial = { $count ->
    [one] Stopped { $count } agent, { $failed } could not be reached.
   *[other] Stopped { $count } agents, { $failed } could not be reached.
}

# Input bar and header toolbar labels
terminal-input-attach-context = Attach context
terminal-input-mode-terminal = Terminal
terminal-input-mode-agent = Agent mode
terminal-input-autodetect-auto = Auto
terminal-input-autodetect-agent = Agent
terminal-input-autodetect-shell = Shell
terminal-input-mode-shortcut-or = { $shortcut } or { $alternative }
terminal-input-new-conversation-blocked-by-command = A new conversation can't start while a terminal command is running.
header-toolbar-item-tabs-panel = Tabs panel
header-toolbar-item-tools-panel = Tools panel
header-toolbar-item-agent-management = Agent management
header-toolbar-item-code-review = Code review
header-toolbar-item-notifications = Notifications

# Workspace toasts
toast-tab-config-remove-failed = Could not remove the tab config: { $error }
toast-conversation-not-in-history = This conversation is not in the local Zaplex history.
toast-agent-host-not-connected = That agent runs on { $host }, which is not connected right now. Open that host first, then try again.
toast-route-daemon-identity-stale = Can't route this session on { $host }: its daemon account identity is stale or unavailable. Refresh the Cockpit and try again.
toast-route-account-identity-missing = Can't route this session on { $host }: its account identity is missing.
toast-remote-agent-actions-unsupported = That agent runs on { $host }. Remote agent actions aren't available on this platform.
toast-resumed-send-command = Resumed on { $host }. Send { $command } in the new tab to run it.
toast-review-open-failed = Could not open the review: { $error }
toast-remote-edit-prepare-failed = Couldn't prepare a local copy of { $file }: { $error }
toast-remote-edit-started = Editing { $file } from { $host }. Each save uploads it back over SFTP.
toast-remote-edit-download-failed = Couldn't download { $file } from { $host }: { $error }
toast-remote-edit-saved = Saved { $file } to { $host }.
toast-remote-edit-save-failed = Couldn't save { $file } to { $host }: { $error }. Your changes are kept at { $path }; save again to retry.
toast-account-routing-needs-persistent-headless-host = Remote AI-account routing requires a persistent host with headless key authentication.
toast-account-routing-needs-native-daemon = Remote AI-account routing requires the native daemon transport.
toast-account-routing-needs-connected-host = Remote AI-account routing requires a connected persistent host session.
toast-account-routing-enable-persistent-sessions = Enable persistent sessions for this host before routing an AI account.
toast-account-routing-needs-headless-key-auth = Remote AI-account routing requires headless key authentication.
toast-ssh-credential-resolve-failed = Could not resolve the SSH credential: { $error }
toast-ssh-key-auth-prepare-failed = Could not prepare secure SSH key authentication: { $error }
toast-no-live-agents-to-stop = No running agents to stop.
toast-conversation-forked = Forked “{ $title }”
toast-workflow-unavailable = This workflow is no longer available.
toast-object-outdated-reload-link = Load the latest version and try again.
cockpit-attention-pulse-shortcuts = { $next } next waiting · { $inbox } open items
keybinding-desc-workspace-open-new-agent-spawn-card = Open “New agent…”
