# Retired task: separate Android verification application

The separate verification application was introduced in commit `096607a`. It used an independent package and learner profile so it could coexist with the main app.

The user subsequently requested a single mainline Saksham app. The verification build option and its CI packaging step have been removed. Use the [mainline Android instructions](../android.md) and [transition record](mainline-android.md). Earlier implementation and artifact evidence remain available in Git history.
