# Powerkit renders these list-specific sections; tmux only supplies alignment.
set -g status 2
set -g 'status-format[0]' '#[align=left range=left #{E:status-left-style}]#[push-default]#(~/.local/bin/aibox-powerkit-render-session)#[pop-default]#[norange default]#[push-default]#{W:#[range=window|#{window_index} #{E:window-status-style}]#{T:window-status-format}#[norange default],#[range=window|#{window_index} #{E:window-status-current-style}]#{T:window-status-current-format}#[norange default]}#[pop-default]#{E:@_powerkit_left_edge_sep}#[nolist align=right range=right #{E:status-right-style}]#[push-default]#(~/.local/bin/aibox-powerkit-render-list right aibox_log,aibox_oom,aibox_proc,aibox_ai,weather,uptime,datetime)#[pop-default]#[norange default]'
set -g 'status-format[1]' '#[align=left]#(~/.local/bin/aibox-powerkit-render-list left forge,kubernetes,terraform,cloud)#[align=right]#(~/.local/bin/aibox-powerkit-render-list right hostname,externalip,ssh,netspeed,ping,cpu,loadavg,memory,swap,disk,gpu)'

# aibox post-PowerKit overrides.
# PowerKit's renderer owns status-format and pane styles when it loads. Keep
# the aibox two-row status shape and pane surfaces authoritative after that
# render pass.
set -g window-style "bg=#1C1E27,fg=#9BA0BC"
set -g window-active-style "bg=#0F111A,fg=#A6ACCD"
set -g pane-border-style "fg=#7A7D8A,bg=#0F111A"
set -g pane-active-border-style "fg=#82AAFF,bg=#0F111A"
set -g pane-border-indicators both
set -g pane-border-format "#[bg=#0F111A]#{?pane_active,#[fg=#82AAFF]#[bold],#[fg=#9BA0BC]#[dim] } #{?client_prefix,PREFIX,NORMAL} #{pane_title} #{pane_current_command} #[bg=#0F111A,fg=#0F111A] "
