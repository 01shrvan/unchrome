# What was converted from NotificationRow.tsx, EmojiSplash.tsx

| | |
|---|---|
| Components converted | 27 |
| Elements converted | 51 |
| Parts that need a person | 19 |
| Styles GPUI has no match for | 2 |
| Values the app has to supply | 89 |

## Needs a person

- onError on <Avatar> | `src/renderer/components/avatars/AvatarWithFallback.tsx:43`
- items added by buildReviewPills | `src/renderer/components/metrics/MetricGroup.tsx:78`
- useEffect runs code when the screen changes | `src/renderer/components/metrics/MetricPills.tsx:64`
- useLayoutEffect runs code when the screen changes | `src/renderer/components/metrics/MetricPills.tsx:105`
- useEffect runs code when the screen changes | `src/renderer/components/metrics/MetricPills.tsx:107`
- useEffect runs code when the screen changes | `src/renderer/components/metrics/MetricPills.tsx:118`
- pop-up in <AnchoredOverlay>, only its button is drawn | `src/renderer/components/metrics/MetricPills.tsx:184`
- onMouseEnter on <button> | `src/renderer/components/metrics/MetricPills.tsx:217`
- onMouseLeave on <button> | `src/renderer/components/metrics/MetricPills.tsx:221`
- onBlur on <button> | `src/renderer/components/metrics/MetricPill.tsx:84`
- onFocus on <button> | `src/renderer/components/metrics/MetricPill.tsx:86`
- onMouseEnter on <button> | `src/renderer/components/metrics/MetricPill.tsx:87`
- onMouseLeave on <button> | `src/renderer/components/metrics/MetricPill.tsx:88`
- pop-up in <AnchoredOverlay>, only its button is drawn | `src/renderer/components/metrics/MetricPill.tsx:100`
- <svg> needs a native version | `src/renderer/components/metrics/SubIssueProgressPill.tsx:28`
- <LabelGroup> needs a native version | `src/renderer/components/metrics/ReactionsPill.tsx:37`
- <LabelGroup> needs a native version | `src/renderer/components/metrics/LabelsPill.tsx:27`
- onKeyDown on <div> | `src/renderer/components/notifications/NotificationRow.tsx:124`
- text written straight into the page by code, shown as plain text | `src/renderer/components/primitives/EmojiText.tsx:13`
- keyboard focus styles
- padding, borders and text size of words inside a line
- translations: the default text of each label was used

## Styles left out

- `translate: 100% 0` | `src/renderer/components/notifications/ExitCollapse.tsx:34`
- `grid-template-rows: 0fr` | `src/renderer/components/notifications/ExitCollapse.tsx:41`

## Values the app has to supply

### NotificationRow

| Field | Type | In the original |
|---|---|---|
| `is_animating_exit` | `bool` | `isAnimatingExit` |
| `unread` | `bool` | `notification.unread` |
| `icon_color` | `SharedString` | `notification.display.icon.color` |
| `icon_type` | `SharedString` | `notification.display.icon.type` |
| `notification_type` | `SharedString` | `formatNotificationType(notification)` |
| `wrap_notification_title` | `bool` | `useSettingsStore((s) => s.wrapNotificationTitle)` |
| `is_group_by_date` | `bool` | `isGroupByDate()` |
| `owner_avatar_url` | `SharedString` | `notification.repository.owner.avatarUrl` |
| `has_broken_avatar_source` | `bool` | `hasBrokenAvatarSource from useState(false)` |
| `owner_type` | `SharedString` | `notification.repository.owner.type` |
| `full_name` | `SharedString` | `notification.repository.fullName` |
| `open_repository` | `Action` | `openRepository(notification.repository);` |
| `show_number` | `bool` | `useSettingsStore((s) => s.showNumber)` |
| `identifier` | `SharedString` | `notification.display.identifier` |
| `parts` | `Vec<NotificationTitlePart>` | `parseInlineCode(title)` |
| `display_title` | `SharedString` | `notification.display.title` |
| `has_user` | `bool` | `notification.subject.user` |
| `user_avatar_url` | `SharedString` | `notification.subject.user.avatarUrl` |
| `notification_footer_has_broken_avatar_source` | `bool` | `hasBrokenAvatarSource from useState(false) in <NotificationFooter>` |
| `user_type` | `SharedString` | `notification.subject.user.type` |
| `open_user_profile` | `Action` | `openUserProfile(user);` |
| `notification_user` | `SharedString` | `getAccountAdapter(notification.account).formatNotificationUser(user)` |
| `avatar_with_fallback_has_broken_avatar_source` | `bool` | `hasBrokenAvatarSource from useState(false) in <AvatarWithFallback>` |
| `default_user_icon` | `SharedString` | `notification.display.defaultUserIcon` |
| `default_user_type` | `SharedString` | `notification.display.defaultUserType` |
| `code` | `SharedString` | `notification.reason.code` |
| `reason_title` | `SharedString` | `getReasonDetails(notification.reason.code).title` |
| `reason_description` | `SharedString` | `getReasonDetails(notification.reason.code).description` |
| `updated_at` | `SharedString` | `notification.updatedAt` |
| `show_pills` | `bool` | `useSettingsStore((s) => s.showPills)` |
| `metric` | `f32` | `index + 1` |
| `has_issue_type` | `bool` | `notification.subject.issueType` |
| `issue_type_color` | `SharedString` | `notification.subject.issueType.color` |
| `notification_subject_issue_type_name` | `Option<AnyElement>` | `notification.subject.issueType.name` |
| `notification_subject_issue_type_name_text` | `SharedString` | `notification.subject.issueType.name` |
| `has_parent_issue` | `bool` | `notification.subject.parentIssue` |
| `number` | `f32` | `notification.subject.parentIssue.number` |
| `handle_click` | `Action` | `openExternalLink(parent.url);` |
| `parent_issue_title` | `SharedString` | `notification.subject.parentIssue.title` |
| `sub_issue_progress_total` | `f32` | `notification.subject.subIssueProgress.total` |
| `has_sub_issue_progress` | `bool` | `notification.subject.subIssueProgress` |
| `completed` | `f32` | `notification.subject.subIssueProgress.completed` |
| `svg` | `Option<AnyElement>` | `<svg> in SubIssueProgressPill.tsx:28` |
| `percent_completed` | `f32` | `notification.subject.subIssueProgress.percentCompleted` |
| `is_stacked` | `bool` | `notification.subject.isStacked` |
| `stack_position` | `f32` | `notification.subject.stackPosition` |
| `stack_depth` | `f32` | `notification.subject.stackDepth` |
| `linked_issues_length` | `f32` | `notification.subject.linkedIssues.length` |
| `open_external_link` | `Action` | `openExternalLink(linkedIssues[0].url);` |
| `issues` | `SharedString` | `linkedIssues.map((issue) => formatGitHubNumber(issue.number)).join(', ')` |
| `has_milestone` | `bool` | `notification.subject.milestone` |
| `milestone_state` | `SharedString` | `notification.subject.milestone.state` |
| `milestone_title` | `SharedString` | `notification.subject.milestone.title` |
| `checks_total` | `f32` | `notification.subject.checks.total` |
| `checks_state` | `SharedString` | `notification.subject.checks.state` |
| `passed` | `f32` | `notification.subject.checks.passed` |
| `description` | `SharedString` | `[ t('metrics.checks_passed', '{{count}} passed', { count: checks.passed }), checks.fail...` |
| `comment_count` | `f32` | `notification.subject.commentCount` |
| `reactions_count` | `f32` | `notification.subject.reactionsCount` |
| `label_group` | `Option<AnyElement>` | `<LabelGroup> in ReactionsPill.tsx:37` |
| `labels_length` | `f32` | `notification.subject.labels.length` |
| `issue_fields_length` | `f32` | `notification.subject.issueFields.length` |
| `field_tokens_length` | `f32` | `(issueFields ?? []).map((field) => ({ text: `${field.name}: ${field.value}`, fillColor:...` |
| `props_contents_type` | `SharedString` | `typeof props.contents` |
| `count` | `f32` | `fieldTokens.length + totalLabelCount` |
| `label_group_2` | `Option<AnyElement>` | `<LabelGroup> in LabelsPill.tsx:27` |
| `count_2` | `f32` | `Math.min(visibleCount, pills.length)` |
| `hidden_pills_length` | `f32` | `pills.slice(count).length` |
| `set_is_overflow_open` | `Action` | `setIsOverflowOpen(true);` |
| `action_notification_interaction` | `Action` | `void openNotification(notification); void runAction(() => markAsDoneOnOpen ? markNotifi...` |
| `feedback` | `SharedString` | `useCopyNotificationLink(notification).feedback` |
| `action` | `SharedString` | `useNotificationActionFailuresStore( (state) => state.failures[notificationFailureKey], ...` |
| `action_mark_as_read` | `Action` | `runAction(() => markNotificationsAsRead([notification]))` |
| `error_type` | `bool` | `useNotificationActionFailuresStore( (state) => state.failures[notificationFailureKey], ...` |
| `has_error_details` | `bool` | `getErrorDetails(failure.error.type)` |
| `error` | `bool` | `useNotificationActionFailuresStore( (state) => state.failures[notificationFailureKey], ...` |
| `error_details_title` | `SharedString` | `getErrorDetails(failure.error.type).title` |
| `error_title` | `SharedString` | `useNotificationActionFailuresStore( (state) => state.failures[notificationFailureKey], ...` |
| `description_text` | `SharedString` | `failureError.descriptions.join(' ')` |
| `is_mark_as_done_feature_supported` | `bool` | `isMarkAsDoneFeatureSupported(notification.account)` |
| `action_mark_as_done` | `Action` | `runAction(() => markNotificationsAsDone([notification]))` |
| `is_unsubscribe_thread_supported` | `bool` | `isUnsubscribeThreadSupported(notification.account)` |
| `action_unsubscribe_from_thread` | `Action` | `runAction(() => unsubscribeNotification(notification))` |
| `copy_link` | `Action` | `void copyLink();` |

### EmojiSplash

| Field | Type | In the original |
|---|---|---|
| `full_height` | `bool` | `fullHeight` |
| `emoji` | `SharedString` | `emoji` |
| `heading` | `SharedString` | `heading` |
| `sub_headings` | `Vec<SharedString>` | `subHeadings` |
| `actions` | `Option<AnyElement>` | `actions` |
