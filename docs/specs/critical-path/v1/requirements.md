# critical-path: requirements (feature, v1)

Normative, *EARS* style. IDs `CRP-NNN` are unique in this slug and never reused. Names are in `interfaces.toml`,
which prevails for them.

## Input and calendar

- **CRP-001** The calculation SHALL take a `Plan` of `gantt-view`, a time zone and `SlackRules`, and SHALL change
  none of them. It SHALL read no clock.
- **CRP-010** The rules SHALL be a work calendar, an optional as-of day and a threshold in minutes of working time
  for nearly critical tasks, 0 for none.
- **CRP-011** Durations, lags, leads and slack SHALL count working time only: each working day is 24 hours of wall
  clock time of the zone, other days take none. Where the calendar states working hours (`capacity-analysis@v1`),
  timed tasks count only the time within them (`CPA-010`) and tasks of days keep their days (`CPA-011`). A change of the
  clock adds nothing. The duration of a task SHALL be
  the working time between its dates, which MAY be none.
- **CRP-012** The start that a task is given SHALL be its earliest possible start. A task of days SHALL start and
  end at midnight: a bound within a day moves it to the next working day.
- **CRP-013** A task finished to 100 % SHALL keep its dates, SHALL have no slack and SHALL never be critical;
  dependencies into it SHALL not move it and it SHALL not limit its predecessors.
- **CRP-014** Without an as-of day, progress below 100 % SHALL not count. With one, work that is left SHALL not be
  done before the start of that day: an unstarted task starts no earlier; a started task keeps its start, takes what
  is left of its duration (of a task of days: whole days, rounded up) from the later of its start and that day, and
  dependencies into its start and those from its start SHALL not limit any latest time.

## Results

- **CRP-020** For each task with a time the result SHALL give earliest and latest start and finish, total slack and
  free slack. The forward pass SHALL keep all dependencies taken into account; the latest times SHALL be the latest
  that keep the end.
- **CRP-021** For a dependency of each of the four types with lag *l*, the named side of the second task SHALL be at
  least *l* of working time after the named side of the first; a negative lag is a lead.
- **CRP-022** The end SHALL be the latest earliest finish of all tasks. Total slack SHALL be the working time by
  which a task can be later without moving it, and free slack without moving it or any earliest time of another task.
  Neither SHALL be negative.
- **CRP-023** A task with total slack 0 that is not finished SHALL be critical; one with more, up to the threshold,
  nearly critical.
- **CRP-024** A dependency SHALL be critical if both its ends are critical, it can still move them and it leaves no
  room (of a first task of days: less than a day).
- **CRP-025** Dependencies whose second side, by the dates of the plan, comes less than the lag in working time after
  the first side SHALL be listed as contradicted, whatever the progress.

## Summary tasks and tasks without a time

- **CRP-030** A finish to start or start to start dependency into a summary task SHALL hold back all tasks below it.
  A finish to start or finish to finish dependency from a summary task SHALL wait for all of them.
- **CRP-031** Dependencies into the finish of a summary, from the start of a summary, between a summary and a task
  below it, and of a task without a time SHALL not be taken into account and SHALL be listed as ignored.
- **CRP-032** A summary task SHALL show the outer times of its parts, their least total slack, no free slack and the
  level of that slack. A task without a time SHALL have no entry. A task without dependencies SHALL count like any
  other, with the end as its limit.

## Errors and cost

- **CRP-040** The calculation SHALL return `invalid_domain` for a calendar without a working weekday,
  `dependency_cycle` with the tasks of one cycle where dependencies and summaries close one, and `overflow` for a
  time beyond the calendar.
- **CRP-041** Its work SHALL grow linearly with tasks plus dependencies, apart from a search by halving among the
  holidays for each date.

## Use

- **CRP-050** The result SHALL give `Critical` marks: the critical tasks without children, on request also the nearly
  critical ones, the critical links and the tasks at their ends.
- **CRP-051** The library SHALL give the slack of a task as a text of `Messages`, amounts in the largest unit of
  days, hours and minutes that holds them exactly, a day being 24 hours of working time, also where the calendar states
  shorter hours.

## Quality

- **Functional suitability (correctness):** in every tested plan, a delay by the total slack moves the end by 0 minutes
  (`CRP-022`).
- **Performance efficiency (time behaviour):** the work grows linearly with tasks plus dependencies; 10,000 tasks are
  calculated in a test (`CRP-041`).
- **Reliability (fault tolerance):** cycles, empty calendars and impossible times give one of 3 errors, never a result
  (`CRP-040`).

## Security and data

The plan and the calendar of the host are held in memory only; nothing is stored, sent or read from a file, a network
or a clock. The result and its errors carry identities and numbers, never titles. *Denial of service:* no function
recurses on the depth of the data, the work is linear (`CRP-041`), and times outside the calendar are refused
(`CRP-040`); the host limits the number of tasks and holidays of untrusted data. No secrets, authentication or
cryptography.
