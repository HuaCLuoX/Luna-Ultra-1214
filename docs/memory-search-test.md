# Hidden-search memory test (macOS)

Test date: 2026-12-15

Setup:

```text
TimlMemBench-generated test conversation, one session
One old fact:
  "我把林舟的旧怀表放在临川的书房了。"
12 newer filler messages
Recent window: last 10 messages
Question:
  "林舟的旧怀表放在哪？"
```

The old fact was outside the recent-10 window.

Result:

```text
model answer: 放在临川的书房。
```

This confirms the Mac Tauri app used its SQLite/BM25 external memory rather than
only the recent conversation. The final answer does not reveal `<search>`.

The test database was removed from the app data directory after verification.
