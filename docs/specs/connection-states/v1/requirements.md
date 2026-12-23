# connection-states: requirements (feature, v1)

Normative, *EARS* style. IDs `CNS-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## All components

- **CNS-001** The components SHALL hold no state, change no host data, do no networking and read no clock.
- **CNS-002** Every text SHALL come from `Messages` or from the host.
- **CNS-003** A state SHALL be told by text and by the shape of a sign, never by color alone.
- **CNS-004** Progress and states SHALL have the role `status`; a failed save and an expired session SHALL have
  the role `alert`.
- **CNS-005** Every action SHALL be a button that works by pointer, `Enter` and `Space`. One press SHALL report
  once. Where the host gives no handler, the button SHALL be disabled.

## Connection and saving

- **CNS-010** The connection SHALL be shown as online, connecting or offline. Only offline SHALL offer retry.
- **CNS-011** Saving SHALL be shown as saved, saving, waiting or failed. All but saved SHALL show the count of the
  host, and only failed SHALL offer retry.
- **CNS-012** The text of `saved` SHALL appear in the state `saved` only.

## Conflicts

- **CNS-020** Each conflict SHALL show the value of the user and the other value side by side, each with its
  heading and the detail of the host.
- **CNS-021** A decision SHALL report the identity of the conflict and the choice. The view SHALL decide nothing:
  the conflict stays until the host removes it.
- **CNS-022** The list SHALL announce the count of conflicts as a status. Without conflicts it SHALL show nothing.
- **CNS-023** The name of each decision button SHALL contain the title of its conflict.

## Permission and session

- **CNS-030** The permission notice SHALL name the action and the reason of the host.
- **CNS-031** The expired session SHALL offer sign-in; the host signs in.
