# InkVault — item map of `crates/app/src/ui/window.rs`

Generated from the parsed syntax tree, not by reading the file. Every line number
is 1-based and inclusive, and comes from the token spans of the AST. Regenerate with
the command in [How to regenerate](#f0-regen); the map goes stale as the file changes.

```text
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window.rs -o docs/working/inkvault-iteration-67-window-rs-map.md
```

<a id="how-to-read"></a>

## How to read this document

| Field | Meaning |
|---|---|
| **Lines** | first–last line of the item, attributes and doc comments included |
| **Len** | lines spanned (`end - start + 1`) — a big number is a big block, not necessarily big logic |
| **Vis** | `pub`, `pub(crate)`, `pub(super)`, `pub(in …)`; `—` is private |
| **Recv** | receiver: `&self`, `&mut self`, `self`; `—` is an associated or free function |
| **Br** | branch count: `if` + `match` arms + loops. The crude cyclomatic numerator |
| **Dep** | deepest nesting of block-introducing expressions (if/match/loop/closure/unsafe) |
| **Doc** | first line of the doc comment, or the `cfg`/`test`/`unsafe` markers |
| **Calls** | name-level call edges. No type resolution — see the caveat in the call-graph section |

Counts are syntactic. `Br` and `Dep` are measured over the body with `syn`'s visitor and
are not a claim about runtime cost; a function with a high `Br` is hard to test, one with a
high `Dep` is hard to read.

<a id="contents"></a>

## Contents

- [How to read this document](#how-to-read)
- [Files](#files)
- [Aggregate](#aggregate)
- [File 1 — `crates/app/src/ui/window.rs`](#f0)
  - [Overview](#f0-overview)
  - [Summary by kind](#f0-summary)
  - [Line-range map (top level)](#f0-lines)
  - [Impls](#f0-impls)
  - [Traits](#f0-traits)
  - [Free functions](#f0-fns)
  - [Types](#f0-types)
  - [Struct fields and enum variants](#f0-members)
  - [Modules](#f0-mods)
  - [Constants, statics, type aliases](#f0-consts)
  - [Tests](#f0-tests)
  - [Function metrics](#f0-metrics)
  - [Call graph](#f0-graph)
  - [Extraction clusters](#f0-clusters)
  - [Documentation coverage](#f0-docs)
  - [Visibility surface](#f0-pub)
  - [Imports](#f0-imports)
  - [Unsafe, panics and unwraps](#f0-audit)
  - [Line budget](#f0-budget)
  - [Refactoring recommendations](#f0-recs)
  - [Index A–Z](#f0-index)
  - [How to regenerate](#f0-regen)

<a id="files"></a>

## Files

| File | Lines | Top items | Items | Fns | Tests | Non-private | Commit |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| `crates/app/src/ui/window.rs` | 41947 | 388 | 1272 | 1019 | 87 | 11 | `9b75371` |

<a id="aggregate"></a>

## Aggregate

_One file — see [Summary by kind](#f0-summary) below._

<a id="f0"></a>

## File 1 — `crates/app/src/ui/window.rs`

<a id="f0-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 41947 |
| Bytes | 1884560 (1840.4 KiB) |
| Top-level items | 388 |
| Items (nested included) | 1272 |
| Functions & methods | 1019 |
| Free functions | 242 — 146 top-level, 96 declared inside a body |
| Impl blocks | 16 |
| Trait impls | 9 |
| Types | 77 |
| Traits | 0 |
| Tests | 84 in 3 test module(s) |
| Doc coverage | 412 / 1261 (32.7%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 9 in production code, 343 in tests (0 todo) |
| Deepest item nesting | 2 |
| Parsed from commit | `9b75371` |
| Working tree | clean |
| Largest item | `impl WorkspaceWindow` — 27978 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `impl WorkspaceWindow` | impl | 6838–34815 | 27978 | 66.7% | 669 items |
| `impl SettingsWindow` | impl | 2855–5081 | 2227 | 5.3% | 38 items |
| `tests` | mod | 39556–41326 | 1771 | 4.2% | 69 items |
| `impl Render for EditorSurface` | trait impl | 35766–36531 | 766 | 1.8% | 1 items |
| `impl EntityInputHandler for WorkspaceWindow` | trait impl | 34848–35363 | 516 | 1.2% | 8 items |
| `iteration27_rename_tests` | mod | 41494–41947 | 454 | 1.1% | 23 items |
| `impl LandingWindow` | impl | 1906–2342 | 437 | 1.0% | 13 items |
| `WorkspaceWindow` | struct | 6433–6825 | 393 | 0.9% | 187 members |
| `impl Render for WorkspaceWindow` | trait impl | 36533–36772 | 240 | 0.6% | 1 items |
| `impl EditorTextLayout` | impl | 5394–5631 | 238 | 0.6% | 9 items |
| `impl Render for LandingWindow` | trait impl | 2344–2560 | 217 | 0.5% | 1 items |
| `iteration33_table_layout_tests` | mod | 41328–41492 | 165 | 0.4% | 9 items |

<a id="f0-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 242 | 6568 | 15.7% |
| method | 777 | 32475 | 77.4% |
| struct | 60 | 935 | 2.2% |
| enum | 17 | 158 | 0.4% |
| type alias | 2 | 14 | 0.0% |
| impl | 16 | 31368 | 74.8% |
| trait impl | 9 | 1902 | 4.5% |
| const | 135 | 445 | 1.1% |
| mod | 3 | 2390 | 5.7% |
| use | 11 | 155 | 0.4% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 1019 — `&self` 216, `&mut self` 541, `self` 4, no receiver 258, `async` 0
- **Visibility**: 9 `pub`, 2 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 1261 private
- **Tests**: 84 covering 2042 lines (4.9%) of the file
- **Documentation**: 412 / 1261 (32.7%) of documentable items

<a id="f0-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–3            3  use           —            crate::platform::media_session::{MediaSession, MediaSessionEven… 
     4–82          79  use           —            crate::{app_events::AppEvent, bootstrap::{self, WorkspaceInit},… 
    83–83           1  use           —            async_channel::{Receiver, Sender}                                
    84–93          10  use           —            gpui::{AnyElement, AnyWindowHandle, App, AppContext, BorderStyl… 
    94–136         43  use           —            inkvault_core::{DocumentId, FileId, Revision, SourceOffset, Utf… 
   137–141          5  use           —            inkvault_search_index::{IndexCommand, IndexDocument, IndexExpec… 
   142–151         10  use           —            std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet, Ve… 
   153–153          1  const         —            EVENT_PUMP                                                       
   154–154          1  const         —            AUTOSAVE_DELAY                                                   
   155–155          1  const         —            SEARCH_DELAY                                                     
   156–156          1  const         —            SPOTLIGHT_CONTENT_DELAY                                          
   157–157          1  const         —            CARET_BLINK                                                      
   162–162          1  const         —            CARET_REVEAL_PRECISE_FRAMES                                      
   163–163          1  const         —            CARET_ENTER_SCROLL_FRAMES                                        
   164–164          1  const         —            CARET_ENTER_SCROLL_FRAME                                         
   165–165          1  const         —            SESSION_WRITE_DELAY                                              
   166–166          1  const         —            LIVE_VIEW_STATE_CAPTURE_INTERVAL                                 
   167–167          1  const         —            SIDEBAR_VIEW_STATE_CAPTURE_INTERVAL                              
   168–168          1  const         —            INDEX_HEALTH_RECHECK_DELAY                                       
   174–174          1  const         —            EXTERNAL_EXISTENCE_POLL_INTERVAL                                 
   179–179          1  const         —            EXTERNAL_EXISTENCE_ACTIVATION_FLOOR                              
   180–180          1  const         —            SCROLLBAR_INSET                                                  
   181–181          1  const         —            SCROLLBAR_WIDTH                                                  
   182–182          1  const         —            SCROLLBAR_MIN_THUMB                                              
   189–189          1  const         —            SIDEBAR_RESIZE_GRAB_WIDTH                                        
   190–190          1  const         —            SIDEBAR_RESIZE_GRAB_OUTSIDE                                      
   191–191          1  const         —            SIDEBAR_RESIZE_GRAB_GROUP                                        
   193–204         12  const         —            SIDEBAR_FILTER_HEIGHT                                            
   205–205          1  const         —            SIDEBAR_FILTER_INPUT_HEIGHT                                      
   206–212          7  const         —            SIDEBAR_FILTER_CLEAR_SIZE                                        
   213–213          1  const         —            SIDEBAR_FILTER_CLEAR_INSET                                       
   214–215          2  const         —            SIDEBAR_FILTER_CLEAR_RESERVE                                     
   217–224          8  const         —            FLAT_ROW_PREVIEW_MAX_CHARS                                       
   226–231          6  const         —            FLAT_PREVIEW_WINDOW_BACK                                         
   233–238          6  const         —            FLAT_PREVIEW_WINDOW_AHEAD                                        
   240–245          6  const         —            FLAT_PREVIEW_CACHE_MAX                                           
   247–248          2  const         —            FLAT_TWO_LINE_LINE_HEIGHT                                        
   250–252          3  const         —            FLAT_TWO_LINE_PREVIEW_SCALE                                      
   254–254          1  const         —            INLINE_TITLE_FONT_SCALE                                          
   255–255          1  const         —            INLINE_TITLE_ROW_HEIGHT                                          
   256–258          3  const         —            INLINE_TITLE_BOTTOM_PADDING                                      
   259–259          1  const         —            TREE_DRAG_THRESHOLD_PX                                           
   260–260          1  const         —            ACTIVITY_RAIL_DRAG_THRESHOLD_PX                                  
   261–267          7  const         —            ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER                               
   268–268          1  const         —            EDITOR_TOOLBAR_HORIZONTAL_PADDING                                
   269–276          8  const         —            TOPBAR_CONTROL_WIDTH                                             
   277–277          1  const         —            TOPBAR_CONTROL_HEIGHT                                            
   278–278          1  const         —            TOPBAR_ICON_SIZE                                                 
   279–279          1  const         —            EDITOR_TOOLBAR_CONTROL_GAP                                       
   280–287          8  const         —            NORMAL_TOPBAR_HEIGHT                                             
   288–295          8  const         —            WINDOWS_CAPTION_BUTTON_WIDTH                                     
   296–302          7  const         —            WINDOWS_FLOATING_CAPTION_HEIGHT                                  
   304–359         56  fn            —            windows_caption_cluster                                          
   361–389         29  fn            —            caption_button                                                   
   391–406         16  fn            —            floating_windows_caption                                         
   408–414          7  fn            —            floating_windows_caption                                         
   415–415          1  const         —            TABBAR_HEIGHT                                                    
   417–422          6  const         —            STATUS_BAR_HEIGHT                                                
   424–429          6  const         —            RAIL_BUTTON_SIZE                                                 
   430–430          1  const         —            RAIL_ICON_SIZE                                                   
   431–431          1  const         —            RAIL_ITEM_GAP                                                    
   432–432          1  const         —            RAIL_HORIZONTAL_PADDING                                          
   434–439          6  const         —            RAIL_SECTION_DIVIDER_WIDTH                                       
   440–440          1  const         —            RAIL_SECTION_DIVIDER_HEIGHT                                      
   441–441          1  const         —            RAIL_SECTION_DIVIDER_ALPHA                                       
   443–456         14  const         —            MAX_ACTIVITY_RAIL_PLUGIN_MODES                                   
   457–457          1  const         —            ACTIVITY_RAIL_INLINE_PLUGIN_MODES                                
   459–464          6  const         —            ACTIVITY_RAIL_OVERFLOW_COLUMNS                                   
   466–471          6  type alias    —            ActivityRailPluginEntry                                          
   473–490         18  fn            —            split_activity_rail_plugins                                      
   492–506         15  fn            —            rail_section_divider                                             
   508–513          6  const         —            TOP_CHROME_COLLAPSED_WIDTH                                       
   515–521          7  const         —            SEARCH_MIN_INDEXED_QUERY_CHARS                                   
   522–522          1  const         —            GIT_HISTORY_POPUP_GAP                                            
   523–523          1  const         —            EDITOR_SCROLL_FALLBACK_ROW_HEIGHT                                
   528–528          1  const         —            EDITOR_DRAG_AUTOSCROLL_BAND                                      
   529–529          1  const         —            EDITOR_DRAG_AUTOSCROLL_MAX_STEP                                  
   530–530          1  const         —            EDITOR_DRAG_AUTOSCROLL_TICK                                      
   534–534          1  const         —            EDITOR_LIST_OVERDRAW_PX                                          
   538–538          1  const         —            EDITOR_PREPARED_BLOCK_CACHE_LIMIT                                
   539–539          1  const         —            EDITOR_SHAPED_LINE_CACHE_LIMIT                                   
   540–540          1  const         —            EDITOR_NUMBER_SHAPE_CACHE_LIMIT                                  
   541–543          3  const         —            EDITOR_TABLE_METRICS_CACHE_LIMIT                                 
   544–545          2  const         —            TABLE_CELL_PADDING_X                                             
   546–547          2  const         —            TABLE_CELL_RULE_WIDTH                                            
   548–549          2  const         —            TABLE_ROW_EDGE_WIDTH                                             
   550–550          1  const         —            TRANSFORM_PREVIEW_OVERDRAW_PX                                    
   551–551          1  const         —            GIT_STATUS_DELAY                                                 
   552–552          1  const         —            GIT_CHANGES_REFRESH_INTERVAL                                     
   553–553          1  const         —            GIT_HISTORY_LIMIT                                                
   554–554          1  const         —            MINIMAP_UPDATE_DELAY                                             
   555–555          1  const         —            MINIMAP_RETRY_DELAY                                              
   556–556          1  const         —            MINIMAP_AUTO_LINE_THRESHOLD                                      
   557–557          1  const         —            MINIMAP_WHEEL_LINE_PX                                            
   558–558          1  const         —            MINIMAP_WHEEL_SCROLL_MULTIPLIER                                  
   559–559          1  const         —            MINIMAP_DRAG_THRESHOLD_PX                                        
   560–560          1  const         —            SCROLL_TO_TOP_FRAMES                                             
   561–561          1  const         —            SCROLL_TO_TOP_FRAME                                              
   562–571         10  const         —            EDITOR_SCROLL_TWEEN_FRAMES                                       
   572–572          1  const         —            EDITOR_SCROLL_TWEEN_FRAME                                        
   573–587         15  const         —            PAGE_SCROLL_OVERLAP_LINES                                        
   588–590          3  const         —            PAGE_SCROLL_HISTORY_LIMIT                                        
   591–591          1  const         —            BASE_REM_SIZE                                                    
   592–592          1  const         —            UI_ZOOM_STEP                                                     
   593–594          2  const         —            EDITOR_FONT_SIZE_STEP                                            
   595–597          3  const         —            EDITOR_FONT_SIZE_MIN                                             
   598–598          1  const         —            EDITOR_FONT_SIZE_MAX                                             
   599–601          3  const         —            FIND_FIELD_FONT_BASE                                             
   603–609          7  const         —            FIND_BAR_STANDARD_WIDTH                                          
   610–614          5  const         —            FIND_BAR_MIN_WIDTH                                               
   615–616          2  const         —            FIND_BAR_EDGE_INSET                                              
   617–624          8  const         —            FIND_BAR_WIDEN_STRIP_WIDTH                                       
   625–629          5  const         —            FIND_BAR_CONTROL_SIZE                                            
   630–631          2  const         —            FIND_BAR_OPTION_SIZE                                             
   632–638          7  const         —            FIND_BAR_OPTIONS_WIDTH                                           
   639–640          2  const         —            FIND_BAR_GAP                                                     
   641–643          3  const         —            FIND_BAR_OPTION_GAP                                              
   644–648          5  const         —            FIND_BAR_ACTION_WIDTH                                            
   649–650          2  const         —            FIND_BAR_FIELD_COLUMN                                            
   651–673         23  const         —            FIND_BAR_COLUMNS                                                 
   675–680          6  const         —            FIND_BAR_ALL_WIDTH                                               
   682–687          6  const         —            _                                                                
   689–690          2  const         —            FIND_EVENT_TTL                                                   
   692–697          6  const         —            FIND_EVENT_FADE                                                  
   699–704          6  const         —            FIND_COUNT_ALPHA                                                 
   705–705          1  const         —            FIND_COUNT_EMPTY_ALPHA                                           
   706–706          1  const         —            FIND_EVENT_ALPHA                                                 
   708–715          8  const         —            FIND_REGEX_METACHARACTERS                                        
   717–722          6  const         —            FIND_END_OF_MATCHES_NOTICE                                       
   723–723          1  const         —            FIND_START_OF_MATCHES_NOTICE                                     
   724–730          7  const         —            FIND_COUNT_PENDING_LABEL                                         
   731–733          3  const         —            FIND_NO_MORE_BELOW                                               
   734–734          1  const         —            FIND_NO_MORE_ABOVE                                               
   736–740          5  const         —            FIND_MATCH_OUTLINE_WIDTH                                         
   741–746          6  const         —            FIND_MATCH_CORNER_RADIUS                                         
   748–753          6  const         —            TOOLTIP_PREVIEW_LINE_CHARS                                       
   755–761          7  fn            —            find_field_slot                                                  
   763–779         17  fn            —            editor_scroll_eased                                              
   781–793         13  fn            —            editor_scroll_tween_line                                         
   795–813         19  fn            —            editor_page_target_y                                             
   815–896         82  fn            —            editor_page_offset_for_y                                         
   898–921         24  struct        —            EditorPagePath                                                   
   923–932         10  impl          —            impl EditorPagePath                                              → [impl](#f0-at-923)
   934–946         13  fn            —            editor_page_down_path                                            
   948–962         15  fn            —            editor_page_up_path                                              
   964–970          7  fn            —            editor_list_offsets_match                                        
   972–978          7  const         —            SPINNER_GLYPH_STEP                                               
   980–995         16  fn            —            loading_spinner_glyph                                            
   997–1003         7  fn            —            search_result_tooltip_key                                        
  1005–1025        21  fn            —            spotlight_title_text                                             
  1027–1035         9  fn            —            spotlight_highlight_terms                                        
  1037–1039         3  fn            —            activity_rail_plugin_key                                         
  1041–1054        14  fn            —            ordered_visible_activity_rail_keys                               
  1056–1103        48  fn            —            reordered_activity_rail_preference                               
  1105–1107         3  fn            —            minimap_wheel_scroll_distance                                    
  1109–1117         9  const         —            TREE_LABEL_OPTIONS                                               
  1119–1129        11  fn            —            tree_label_color                                                 
  1131–1138         8  const         —            TAB_LABEL_TINT_ALPHA                                             
  1139–1139         1  const         —            TAB_LABEL_TINT_ALPHA_ACTIVE                                      
  1141–1167        27  fn            —            tab_ground                                                       
  1169–1180        12  fn            —            tab_label_color_name                                             
  1182–1216        35  fn            —            selection_highlight_halves                                       
  1218–1224         7  fn            —            unix_now_ms                                                      
  1226–1233         8  fn            —            git_auto_commit_interval_label                                   
  1235–1244        10  fn            —            next_git_auto_commit_interval                                    
  1246–1272        27  fn            —            breadcrumb_parts                                                 
  1274–1285        12  fn            —            middle_ellipsis                                                  
  1287–1306        20  fn            —            relative_modified_label                                          
  1308–1324        17  fn            —            soft_wrap_filename                                               
  1326–1340        15  fn            —            utc_timestamp_label                                              
  1344–1355        12  fn            —            civil_from_days                                                  
  1357–1366        10  fn            —            effective_external_status                                        
  1368–1381        14  fn            —            external_entry_needs_save_as                                     
  1383–1405        23  fn            —            external_status_color                                            
  1407–1413         7  fn            —            external_status_has_dot                                          
  1415–1482        68  fn            —            external_status_control                                          
  1484–1507        24  fn            —            flat_node_display_name                                           
  1509–1521        13  struct        —            FlatPreviewEntry                                                 
  1523–1547        25  fn            —            flat_row_preview                                                 
  1549–1564        16  fn            —            flat_preview_window                                              
  1566–1606        41  fn            —            rebase_source_ranges_after_edit                                  
  1615–1620         6  fn            —            normalize_editor_paste_text                                      
  1622–1645        24  fn            —            shaped_single_line_width                                         
  1647–1679        33  fn            —            filter_match_highlights                                          
  1681–1726        46  fn            —            trailing_ellipsis_to_width                                       
  1728–1849       122  fn            —            excerpt_around_ranges_to_width                                   
  1851–1888        38  fn            —            match_centred_char_window                                        
  1890–1894         5  struct        —            VaultManagerMenuState                                            
  1896–1904         9  struct        pub          LandingWindow                                                    
  1906–2342       437  impl          —            impl LandingWindow                                               → [impl](#f0-at-1906)
  2344–2560       217  trait impl    —            impl Render for LandingWindow                                    → [impl](#f0-at-2344)
  2562–2567         6  enum          —            RenameSurface                                                    
  2569–2580        12  struct        —            RenameEdit                                                       
  2582–2587         6  struct        —            ExpectedSelfRename                                               
  2589–2608        20  struct        —            PendingRenamePreview                                             
  2610–2621        12  struct        —            PendingGitRenameDecision                                         
  2623–2629         7  struct        —            GitRenameInFlight                                                
  2631–2640        10  enum          —            ContextMenuTarget                                                
  2642–2648         7  struct        —            ContextMenuState                                                 
  2650–2665        16  struct        —            ContextMenuSpelling                                              
  2667–2671         5  const         —            CONTEXT_MENU_SPELLING_ROWS                                       
  2673–2681         9  const         —            CONTEXT_MENU_SPELLING_ROW_IDS                                    
  2683–2687         5  struct        —            PendingSpellSuggestion                                           
  2689–2698        10  struct        —            SpellSuggestionMenu                                              
  2700–2704         5  enum          —            NavigationDisposition                                            
  2706–2716        11  enum          —            SettingsSection                                                  
  2718–2757        40  impl          —            impl SettingsSection                                             → [impl](#f0-at-2718)
  2759–2765         7  enum          —            FontSettingTarget                                                
  2767–2776        10  impl          —            impl FontSettingTarget                                           → [impl](#f0-at-2767)
  2778–2798        21  struct        pub          SettingsWindow                                                   
  2800–2853        54  fn            —            validate_tts_manifest_exports                                    
  2855–5081      2227  impl          —            impl SettingsWindow                                              → [impl](#f0-at-2855)
  5083–5172        90  trait impl    —            impl Render for SettingsWindow                                   → [impl](#f0-at-5083)
  5174–5188        15  fn            —            plugin_manifest_color                                            
  5190–5198         9  enum          —            ScrollbarKind                                                    
  5200–5204         5  struct        —            ScrollbarDrag                                                    
  5206–5213         8  struct        —            MinimapPointerGesture                                            
  5215–5219         5  enum          —            SidebarFileView                                                  
  5221–5226         6  enum          —            SidebarPanelMode                                                 
  5228–5234         7  struct        —            TreeDragState                                                    
  5236–5240         5  enum          —            ActivityRailSection                                              
  5242–5246         5  struct        —            ActivityRailItem                                                 
  5248–5253         6  struct        —            ActivityRailDragState                                            
  5255–5262         8  type alias    —            SidebarFilterState                                               
  5264–5282        19  enum          —            FileOperationKind                                                
  5284–5302        19  impl          —            impl FileOperationKind                                           → [impl](#f0-at-5284)
  5304–5308         5  struct        —            PendingFileOperation                                             
  5310–5314         5  struct        —            PendingVaultSwitch                                               
  5316–5320         5  struct        —            ExternalClosePrompt                                              
  5322–5327         6  struct        —            EditorShapedLineLayout                                           
  5329–5339        11  fn            —            wrapped_row_index                                                
  5341–5386        46  fn            —            match_row_segments                                               
  5388–5392         5  enum          —            EditorTextLayout                                                 
  5394–5631       238  impl          —            impl EditorTextLayout                                            → [impl](#f0-at-5394)
  5633–5644        12  struct        —            EditorBlockLayout                                                
  5646–5650         5  impl          —            impl EditorBlockLayout                                           → [impl](#f0-at-5646)
  5652–5662        11  fn            —            editor_block_layout_for_line                                     
  5664–5679        16  struct        —            EditorPointerRowLayout                                           
  5681–5688         8  struct        —            EditorPointerCellLayout                                          
  5690–5701        12  struct        —            EditorDragAutoscroll                                             
  5703–5715        13  struct        —            PendingEditorBlockLayout                                         
  5717–5727        11  impl          —            impl PendingEditorBlockLayout                                    → [impl](#f0-at-5717)
  5729–5735         7  struct        —            PendingTransformPreview                                          
  5737–5741         5  struct        —            PluginCommandChoice                                              
  5743–5753        11  struct        —            PluginCommandPicker                                              
  5755–5761         7  struct        —            EditorFontMetricsCache                                           
  5763–5770         8  struct        —            EditorPreparedBlockKey                                           
  5772–5775         4  struct        —            EditorPreparedBlockCacheEntry                                    
  5777–5782         6  struct        —            EditorPreparedBlockCache                                         
  5784–5788         5  struct        —            EditorShapedLineKey                                              
  5790–5793         4  struct        —            EditorShapedLineCacheEntry                                       
  5795–5800         6  struct        —            EditorShapedLineCache                                            
  5802–5807         6  struct        —            EditorNumberShapeKey                                             
  5809–5812         4  struct        —            EditorNumberShapeCacheEntry                                      
  5814–5819         6  struct        —            EditorNumberShapeCache                                           
  5821–5826         6  struct        —            EditorTableMetrics                                               
  5828–5832         5  struct        —            EditorTableMetricsEntry                                          
  5834–5844        11  struct        —            EditorTableMetricsCache                                          
  5846–5878        33  impl          —            impl EditorTableMetricsCache                                     → [impl](#f0-at-5846)
  5880–5950        71  impl          —            impl EditorPreparedBlockCache                                    → [impl](#f0-at-5880)
  5952–6019        68  impl          —            impl EditorShapedLineCache                                       → [impl](#f0-at-5952)
  6021–6088        68  impl          —            impl EditorNumberShapeCache                                      → [impl](#f0-at-6021)
  6090–6097         8  struct        —            EditorTypographySignature                                        
  6099–6111        13  struct        —            EditorSurface                                                    
  6113–6205        93  impl          —            impl EditorSurface                                               → [impl](#f0-at-6113)
  6207–6214         8  struct        —            TreeProjectionCache                                              
  6216–6231        16  fn            —            tree_projection_cache_matches                                    
  6233–6235         3  struct        —            ControlTooltip                                                   
  6237–6251        15  trait impl    —            impl Render for ControlTooltip                                   → [impl](#f0-at-6237)
  6253–6257         5  enum          —            FileTooltipPlacement                                             
  6259–6267         9  struct        —            FileTooltipOverlay                                               
  6269–6278        10  struct        —            FileTooltipPreview                                               
  6280–6282         3  struct        —            TtsRenderQueueTooltip                                            
  6284–6306        23  trait impl    —            impl Render for TtsRenderQueueTooltip                            → [impl](#f0-at-6284)
  6308–6313         6  struct        —            QueuedTtsRender                                                  
  6315–6319         5  struct        —            PendingTtsConsent                                                
  6321–6328         8  enum          —            PendingTtsAction                                                 
  6330–6336         7  struct        —            PendingReadAloudDocumentChange                                   
  6338–6372        35  struct        —            EditorScrollRequest                                              
  6374–6391        18  enum          —            EditorPageTurn                                                   
  6393–6404        12  struct        —            CodeCopyConfirmation                                             
  6406–6407         2  const         —            CODE_COPY_CONFIRMATION_TTL                                       
  6409–6414         6  const         —            CODE_COPY_CONTROL_MIN_WIDTH                                      
  6416–6431        16  struct        —            ReplaceUndoReveal                                                
  6433–6825       393  struct        pub          WorkspaceWindow                                                  
  6827–6836        10  enum          —            LinkDestination                                                  
  6838–34815    27978  impl          —            impl WorkspaceWindow                                             → [impl](#f0-at-6838)
 34817–34846       30  trait impl    —            impl Drop for WorkspaceWindow                                    → [impl](#f0-at-34817)
 34848–35363      516  trait impl    —            impl EntityInputHandler for WorkspaceWindow                      → [impl](#f0-at-34848)
 35365–35369        5  trait impl    —            impl Focusable for WorkspaceWindow                               → [impl](#f0-at-35365)
 35371–35399       29  fn            —            editor_block_has_dynamic_decorations                             
 35401–35415       15  fn            —            editor_block_is_shaped_line_eligible                             
 35417–35477       61  fn            —            editor_shaped_text_runs                                          
 35479–35496       18  fn            —            shape_editor_static_line                                         
 35498–35522       25  fn            —            shape_editor_number                                              
 35524–35564       41  fn            —            measure_table_text                                               
 35566–35624       59  fn            —            table_column_metrics_px                                          
 35626–35658       33  fn            —            table_cell_box_widths                                            
 35660–35680       21  fn            —            editor_shaped_number_canvas                                      
 35682–35706       25  fn            —            editor_shaped_line_canvas                                        
 35708–35764       57  fn            —            render_editor_surface_scrollbar                                  
 35766–36531      766  trait impl    —            impl Render for EditorSurface                                    → [impl](#f0-at-35766)
 36533–36772      240  trait impl    —            impl Render for WorkspaceWindow                                  → [impl](#f0-at-36533)
 36774–36785       12  fn            —            compact_single_line_preview                                      
 36787–36823       37  fn            —            find_regex_shaded_ranges                                         
 36825–36852       28  fn            —            find_field_text_run                                              
 36854–36881       28  fn            —            find_count_label                                                 
 36883–36906       24  fn            —            replacement_summary                                              
 36908–36915        8  fn            —            character_count                                                  
 36917–36944       28  fn            —            inline_title_styled_text                                         
 36946–37230      285  fn            —            render_inline_title_block                                        
 37232–38168      937  fn            —            render_editor_block                                              
 38170–38181       12  fn            —            editor_pointer_row_for_point                                     
 38183–38200       18  fn            —            spelling_block_height                                            
 38202–38217       16  fn            —            editor_offset_for_pointer                                        
 38219–38240       22  fn            —            source_offset_for_pointer_row                                    
 38242–38265       24  fn            —            pointer_cell_for_point                                           
 38267–38280       14  fn            —            pointer_cell_horizontal_distance                                 
 38282–38303       22  fn            —            editor_pointer_row_for_selection                                 
 38305–38316       12  fn            —            pointer_row_vertical_distance                                    
 38318–38348       31  fn            —            source_offset_for_pointer                                        
 38350–38430       81  fn            —            find_match_outline_overlay                                       
 38432–38444       13  fn            —            clip_highlights                                                  
 38446–38455       10  fn            —            clamp_char_boundary                                              
 38457–38470       14  fn            —            rename_cursor_for_position                                       
 38472–38477        6  enum          —            RenameWordClass                                                  
 38479–38487        9  fn            —            rename_word_class                                                
 38489–38527       39  fn            —            rename_word_range                                                
 38529–38543       15  fn            pub(crate)   word_range_utf16                                                 
 38545–38563       19  fn            —            apply_rename_pointer_press                                       
 38565–38569        5  fn            —            rename_selection_range                                           
 38571–38577        7  fn            —            rename_prepare_selection                                         
 38579–38587        9  fn            —            rename_finish_selection                                          
 38589–38595        7  fn            —            rename_finish_pointer_selection                                  
 38597–38605        9  fn            —            delete_rename_selection                                          
 38607–38617       11  fn            —            replace_rename_selection                                         
 38619–38638       20  fn            —            sanitize_save_suggestion                                         
 38640–38647        8  fn            —            previous_char_boundary                                           
 38649–38655        7  fn            —            next_char_boundary                                               
 38657–38681       25  fn            —            caret_visibility_scroll_delta                                    
 38683–38704       22  fn            —            editor_platform_replacement_range                                
 38706–38718       13  fn            —            editor_body_layout_local_byte                                    
 38720–38745       26  fn            —            code_block_rounding                                              
 38747–38772       26  fn            —            code_block_copy_range                                            
 38774–38782        9  fn            —            git_history_date_label                                           
 38784–38786        3  fn            —            git_history_day_label                                            
 38788–38795        8  fn            —            editor_selection_anchor_offset                                   
 38797–38806       10  fn            —            editor_current_selection_range                                   
 38808–38831       24  fn            —            editor_source_offset_from_utf16                                  
 38833–38840        8  fn            —            editor_source_range_from_utf16                                   
 38842–38850        9  fn            —            editor_utf16_range_from_source                                   
 38852–38871       20  fn            pub(crate)   utf8_offset_for_utf16_in_str                                     
 38873–38882       10  fn            —            ui_text_scale                                                    
 38884–38886        3  fn            —            scaled_ui_text_px                                                
 38888–38891        4  fn            —            ui_text_px                                                       
 38893–38900        8  fn            —            ui_px                                                            
 38902–38931       30  fn            —            editor_drag_autoscroll_step                                      
 38933–38953       21  fn            —            read_aloud_highlight_for_revision                                
 38955–38967       13  struct        —            EditorScrollbarFrameUnits                                        
 38969–38991       23  enum          —            EditorPositionAuthority                                          
 38993–39036       44  fn            —            editor_scrollbar_frame_units                                     
 39038–39056       19  fn            —            wrap_aware_visible_units                                         
 39058–39064        7  fn            —            scrollbar_progress_from_units                                    
 39066–39096       31  fn            —            measured_block_line_height                                       
 39098–39105        8  fn            —            stable_block_span                                                
 39107–39128       22  fn            —            stable_block_height                                              
 39130–39140       11  fn            —            stable_fraction_within_block                                     
 39142–39171       30  fn            —            stable_offset_within_block                                       
 39173–39180        8  fn            —            center_fixed_row_list_item                                       
 39182–39198       17  fn            —            vertical_scrollbar_geometry                                      
 39200–39262       63  fn            —            start_watcher_service                                            
 39264–39384      121  fn            —            start_initial_index                                              
 39386–39409       24  fn            —            index_document                                                   
 39411–39424       14  fn            —            selected_character_count                                         
 39426–39442       17  fn            —            read_aloud_offset_in_chunk                                       
 39444–39452        9  fn            —            read_aloud_position                                              
 39454–39472       19  fn            —            focus_mode_panel_transition                                      
 39474–39476        3  fn            —            path_is_within                                                   
 39478–39480        3  fn            —            normalize_rename_stem                                            
 39482–39489        8  fn            —            rename_scroll_offset                                             
 39491–39505       15  fn            —            rename_lane_width                                                
 39507–39521       15  fn            —            rename_target_relative_path                                      
 39523–39535       13  fn            —            watcher_echo_matches_known_rename                                
 39537–39548       12  fn            —            rewritten_relative_path                                          
 39550–39554        5  fn            —            is_markdown_path                                                 
 39556–41326     1771  mod           —            tests                                                            → [tests](#f0-tests)
 41328–41492      165  mod           —            iteration33_table_layout_tests                                   → [tests](#f0-tests)
 41494–41947      454  mod           —            iteration27_rename_tests                                         → [tests](#f0-tests)
```

<a id="f0-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl EditorPagePath`](#f0-at-923) | impl | 923–932 | 10 | 0.0% | 1 | 1 |
| [`impl LandingWindow`](#f0-at-1906) | impl | 1906–2342 | 437 | 1.0% | 13 | 13 |
| [`impl Render for LandingWindow`](#f0-at-2344) | trait impl | 2344–2560 | 217 | 0.5% | 1 | 1 |
| [`impl SettingsSection`](#f0-at-2718) | impl | 2718–2757 | 40 | 0.1% | 3 | 3 |
| [`impl FontSettingTarget`](#f0-at-2767) | impl | 2767–2776 | 10 | 0.0% | 1 | 1 |
| [`impl SettingsWindow`](#f0-at-2855) | impl | 2855–5081 | 2227 | 5.3% | 38 | 38 |
| [`impl Render for SettingsWindow`](#f0-at-5083) | trait impl | 5083–5172 | 90 | 0.2% | 1 | 1 |
| [`impl FileOperationKind`](#f0-at-5284) | impl | 5284–5302 | 19 | 0.0% | 2 | 2 |
| [`impl EditorTextLayout`](#f0-at-5394) | impl | 5394–5631 | 238 | 0.6% | 9 | 9 |
| [`impl EditorBlockLayout`](#f0-at-5646) | impl | 5646–5650 | 5 | 0.0% | 1 | 1 |
| [`impl PendingEditorBlockLayout`](#f0-at-5717) | impl | 5717–5727 | 11 | 0.0% | 1 | 1 |
| [`impl EditorTableMetricsCache`](#f0-at-5846) | impl | 5846–5878 | 33 | 0.1% | 2 | 2 |
| [`impl EditorPreparedBlockCache`](#f0-at-5880) | impl | 5880–5950 | 71 | 0.2% | 4 | 4 |
| [`impl EditorShapedLineCache`](#f0-at-5952) | impl | 5952–6019 | 68 | 0.2% | 4 | 4 |
| [`impl EditorNumberShapeCache`](#f0-at-6021) | impl | 6021–6088 | 68 | 0.2% | 4 | 4 |
| [`impl EditorSurface`](#f0-at-6113) | impl | 6113–6205 | 93 | 0.2% | 4 | 4 |
| [`impl Render for ControlTooltip`](#f0-at-6237) | trait impl | 6237–6251 | 15 | 0.0% | 1 | 1 |
| [`impl Render for TtsRenderQueueTooltip`](#f0-at-6284) | trait impl | 6284–6306 | 23 | 0.1% | 1 | 1 |
| [`impl WorkspaceWindow`](#f0-at-6838) | impl | 6838–34815 | 27978 | 66.7% | 669 | 669 |
| [`impl Drop for WorkspaceWindow`](#f0-at-34817) | trait impl | 34817–34846 | 30 | 0.1% | 1 | 1 |
| [`impl EntityInputHandler for WorkspaceWindow`](#f0-at-34848) | trait impl | 34848–35363 | 516 | 1.2% | 8 | 8 |
| [`impl Focusable for WorkspaceWindow`](#f0-at-35365) | trait impl | 35365–35369 | 5 | 0.0% | 1 | 1 |
| [`impl Render for EditorSurface`](#f0-at-35766) | trait impl | 35766–36531 | 766 | 1.8% | 1 | 1 |
| [`impl Render for WorkspaceWindow`](#f0-at-36533) | trait impl | 36533–36772 | 240 | 0.6% | 1 | 1 |
| [`impl PageSim`](#f0-at-39615) | impl | 39615–39674 | 60 | 0.1% | 5 | 5 |

<a id="f0-at-923"></a>

#### `impl EditorPagePath` — lines 923–932 · 10 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 924–931 | 8 | — | self | 0 | 0 | `at` | The offset one frame of the turn lands on, `eased` being the curve's progress in `0.0..=1.0`. |

<a id="f0-at-1906"></a>

#### `impl LandingWindow` — lines 1906–2342 · 437 lines · 13 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1907–1921 | 15 | pub | — | 0 | 2 | `new` | — |
| 1923–1942 | 20 | pub | — | 0 | 2 | `for_vault_manager` | — |
| 1944–1963 | 20 | pub | — | 0 | 2 | `with_error` | — |
| 1965–2024 | 60 | — | &mut self | 5 | 7 | `open_path` | 1 await |
| 2026–2037 | 12 | — | &mut self | 1 | 4 | `open_vault` | 1 await |
| 2039–2052 | 14 | — | &mut self | 2 | 2 | `open_system_external_vault` | — |
| 2054–2065 | 12 | — | &mut self | 0 | 4 | `open_path_in_new_window` | — |
| 2067–2083 | 17 | — | &mut self | 2 | 3 | `remove_recent_vault` | — |
| 2085–2162 | 78 | — | &self | 1 | 3 | `render_vault_manager_context_menu` | — |
| 2164–2168 | 5 | — | &mut self | 0 | 0 | `show_sync_mock` | — |
| 2170–2174 | 5 | — | &mut self | 0 | 0 | `show_language_mock` | — |
| 2176–2279 | 104 | — | &self | 2 | 5 | `render_recent_vaults` | — |
| 2281–2341 | 61 | — | — | 1 | 2 | `landing_action_row` | — |

<a id="f0-at-2344"></a>

#### `impl Render for LandingWindow` — lines 2344–2560 · 217 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2345–2559 | 215 | — | &mut self | 0 | 2 | `render` | — |

<a id="f0-at-2718"></a>

#### `impl SettingsSection` — lines 2718–2757 · 40 lines · 3 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2719–2730 | 12 | — | self | 8 | 1 | `title` | — |
| 2732–2743 | 12 | — | self | 8 | 1 | `preference` | — |
| 2745–2756 | 12 | — | — | 8 | 1 | `from_preference` | — |

<a id="f0-at-2767"></a>

#### `impl FontSettingTarget` — lines 2767–2776 · 10 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2768–2775 | 8 | — | self | 4 | 1 | `title` | — |

<a id="f0-at-2855"></a>

#### `impl SettingsWindow` — lines 2855–5081 · 2227 lines · 38 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2856–2922 | 67 | pub | — | 2 | 6 | `new` | 1 await |
| 2924–2975 | 52 | — | &mut self | 2 | 6 | `apply_to_workspace` | — |
| 2977–2981 | 5 | — | &mut self | 1 | 1 | `begin_theme_preview` | — |
| 2983–2996 | 14 | — | &mut self | 0 | 0 | `preview_theme_mode` | — |
| 2998–3014 | 17 | — | &mut self | 2 | 1 | `preview_theme_variant` | — |
| 3016–3022 | 7 | — | &mut self | 0 | 0 | `preview_default_theme` | — |
| 3024–3048 | 25 | — | &mut self | 3 | 5 | `commit_theme_preview` | — |
| 3050–3058 | 9 | pub | &mut self | 0 | 1 | `cancel_theme_preview` | — |
| 3060–3083 | 24 | — | &mut self | 2 | 6 | `reload_themes` | 1 await |
| 3085–3136 | 52 | — | &mut self | 4 | 8 | `install_local_theme` | 2 await |
| 3138–3149 | 12 | — | — | 0 | 2 | `publish_plugin_catalog` | — |
| 3151–3166 | 16 | — | &self | 0 | 4 | `run_plugin_command_from_settings` | — |
| 3168–3208 | 41 | — | &mut self | 1 | 4 | `configure_read_aloud_from_settings` | — |
| 3210–3236 | 27 | — | &mut self | 0 | 5 | `clear_read_aloud_consent_for_plugin` | — |
| 3238–3278 | 41 | — | &mut self | 4 | 5 | `set_plugin_secret_from_clipboard` | 1 await |
| 3280–3308 | 29 | — | &mut self | 3 | 5 | `clear_plugin_secret` | 1 await |
| 3310–3362 | 53 | — | &mut self | 3 | 5 | `install_local_plugin` | 2 await |
| 3364–3434 | 71 | — | &mut self | 6 | 10 | `set_plugin_enabled` | 1 await |
| 3436–3466 | 31 | — | &mut self | 3 | 5 | `uninstall_plugin` | 1 await |
| 3468–3499 | 32 | — | &mut self | 10 | 2 | `cycle_font` | — |
| 3501–3517 | 17 | — | &mut self | 4 | 2 | `adjust_font` | — |
| 3519–3526 | 8 | — | &self | 4 | 1 | `font_family_for_target` | — |
| 3528–3543 | 16 | — | &mut self | 4 | 1 | `set_font_family` | — |
| 3545–3552 | 8 | — | — | 4 | 1 | `default_font_family` | — |
| 3554–3556 | 3 | — | &mut self | 0 | 0 | `reset_font_family` | — |
| 3558–3567 | 10 | — | &mut self | 4 | 1 | `reset_font_size` | — |
| 3569–3578 | 10 | — | &mut self | 1 | 2 | `apply_editor_font_preset` | — |
| 3580–3599 | 20 | — | &mut self | 2 | 5 | `remember_section` | — |
| 3601–3744 | 144 | — | &mut self | 3 | 6 | `render_standalone_font_picker` | — |
| 3746–3771 | 26 | — | — | 0 | 1 | `control_button` | — |
| 3773–3806 | 34 | — | — | 0 | 0 | `setting_row` | — |
| 3808–3834 | 27 | — | &self | 2 | 2 | `nav_item` | — |
| 3836–3888 | 53 | — | &self | 0 | 2 | `font_control` | — |
| 3890–3926 | 37 | — | &self | 0 | 1 | `font_size_control` | — |
| 3928–3953 | 26 | — | &self | 3 | 2 | `theme_mode_button` | — |
| 3955–4044 | 90 | — | &self | 10 | 2 | `theme_variant_card` | — |
| 4046–4201 | 156 | — | &self | 7 | 2 | `theme_controls` | — |
| 4203–5080 | 878 | — | &self | 37 | 10 | `section_content` | — |

<a id="f0-at-5083"></a>

#### `impl Render for SettingsWindow` — lines 5083–5172 · 90 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 5084–5171 | 88 | — | &mut self | 0 | 2 | `render` | — |

<a id="f0-at-5284"></a>

#### `impl FileOperationKind` — lines 5284–5302 · 19 lines · 2 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 5285–5292 | 8 | — | &self | 1 | 1 | `source` | — |
| 5294–5301 | 8 | — | &self | 4 | 1 | `progress_message` | — |

<a id="f0-at-5394"></a>

#### `impl EditorTextLayout` — lines 5394–5631 · 238 lines · 9 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 5395–5400 | 6 | — | &self | 2 | 1 | `len` | — |
| 5402–5407 | 6 | — | &self | 2 | 1 | `line_height` | — |
| 5409–5416 | 8 | — | &self | 2 | 3 | `bounds` | — |
| 5418–5430 | 13 | — | &self | 2 | 2 | `position_for_index` | — |
| 5432–5453 | 22 | — | &self | 0 | 5 | `starts_a_wrapped_row` | Whether `index` sits exactly on a soft-wrap boundary — that is, whether it is the first byte |
| 5455–5470 | 16 | — | &self | 1 | 1 | `caret_position_for_index` | Caret affinity differs from selection geometry at an exact soft-wrap boundary: GPUI's |
| 5472–5524 | 53 | — | &self | 1 | 3 | `spoken_row_extent` | The **visual row** that `index` starts on, as `(top, width)` in window coordinates: where |
| 5526–5608 | 83 | — | &self | 3 | 4 | `range_row_rects` | The rectangles a byte range covers, one per visual row it spans, in window coordinates. |
| 5610–5630 | 21 | — | &self | 4 | 3 | `index_for_position` | — |

<a id="f0-at-5646"></a>

#### `impl EditorBlockLayout` — lines 5646–5650 · 5 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 5647–5649 | 3 | — | &self | 0 | 0 | `block` | — |

<a id="f0-at-5717"></a>

#### `impl PendingEditorBlockLayout` — lines 5717–5727 · 11 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 5718–5726 | 9 | — | — | 0 | 0 | `text` | A row that is one run of text: one layout, no cells. Every row except a rendered Markdown |

<a id="f0-at-5846"></a>

#### `impl EditorTableMetricsCache` — lines 5846–5878 · 33 lines · 2 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 5847–5859 | 13 | — | &self | 0 | 2 | `get` | — |
| 5861–5877 | 17 | — | &mut self | 1 | 1 | `insert` | — |

<a id="f0-at-5880"></a>

#### `impl EditorPreparedBlockCache` — lines 5880–5950 · 71 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 5881–5884 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 5886–5924 | 39 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 5926–5932 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 5934–5949 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f0-at-5952"></a>

#### `impl EditorShapedLineCache` — lines 5952–6019 · 68 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 5953–5956 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 5958–5993 | 36 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 5995–6001 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 6003–6018 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f0-at-6021"></a>

#### `impl EditorNumberShapeCache` — lines 6021–6088 · 68 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 6022–6025 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 6027–6062 | 36 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 6064–6070 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 6072–6087 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f0-at-6113"></a>

#### `impl EditorSurface` — lines 6113–6205 · 93 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 6114–6131 | 18 | — | — | 0 | 1 | `new` | — |
| 6133–6143 | 11 | — | &mut self | 1 | 2 | `projection_generation` | — |
| 6145–6165 | 21 | — | &mut self | 1 | 1 | `typography_generation` | — |
| 6167–6204 | 38 | — | &mut self | 2 | 2 | `editor_text_metrics` | — |

<a id="f0-at-6237"></a>

#### `impl Render for ControlTooltip` — lines 6237–6251 · 15 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 6238–6250 | 13 | — | &mut self | 0 | 0 | `render` | — |

<a id="f0-at-6284"></a>

#### `impl Render for TtsRenderQueueTooltip` — lines 6284–6306 · 23 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 6285–6305 | 21 | — | &mut self | 1 | 1 | `render` | — |

<a id="f0-at-6838"></a>

#### `impl WorkspaceWindow` — lines 6838–34815 · 27978 lines · 669 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 6839–7234 | 396 | pub | — | 16 | 7 | `new` | 1 await |
| 7236–7555 | 320 | — | &mut self | 44 | 4 | `tick` | — |
| 7557–7560 | 4 | — | &mut self | 0 | 0 | `reset_caret_blink` | — |
| 7562–7567 | 6 | — | &mut self | 0 | 0 | `show_notice` | — |
| 7569–7602 | 34 | — | &mut self | 1 | 6 | `confirm_code_copy` | 1 await · Put `COPIED` on the code block that was just copied, and take it off again on its own. |
| 7604–7618 | 15 | — | &mut self | 0 | 0 | `show_find_event` | Put a message on the find bar's own event line for [`FIND_EVENT_TTL`]. |
| 7620–7641 | 22 | — | &self | 0 | 1 | `plugin_tts_backend` | — |
| 7643–7656 | 14 | — | &self | 1 | 2 | `read_aloud_backend_from_settings` | — |
| 7658–7678 | 21 | — | &mut self | 1 | 1 | `select_read_aloud_provider` | — |
| 7680–7705 | 26 | — | &mut self | 2 | 2 | `cycle_read_aloud_provider` | — |
| 7707–7722 | 16 | — | &mut self | 1 | 1 | `cycle_read_aloud_voice` | — |
| 7724–7739 | 16 | — | &mut self | 1 | 1 | `cycle_read_aloud_model` | — |
| 7741–7746 | 6 | — | &mut self | 0 | 0 | `adjust_read_aloud_speed` | — |
| 7748–7761 | 14 | — | &mut self | 1 | 1 | `cycle_read_aloud_style` | — |
| 7763–7776 | 14 | — | &mut self | 1 | 1 | `cycle_read_aloud_request_mode` | — |
| 7778–7789 | 12 | — | &mut self | 0 | 0 | `adjust_read_aloud_chunk_target` | — |
| 7791–7801 | 11 | — | &mut self | 1 | 1 | `start_read_aloud_from_ui` | Start or resume without turning an already playing session into Pause. The central launch |
| 7803–7826 | 24 | — | &mut self | 1 | 1 | `set_read_aloud_follow` | — |
| 7828–7847 | 20 | — | &mut self | 1 | 1 | `disable_read_aloud_follow_for_manual_scroll` | — |
| 7849–7891 | 43 | — | &mut self | 3 | 1 | `disable_read_aloud_follow_for_manual_caret` | A caret the user moved by hand ends follow, exactly like a manual scroll does. |
| 7893–7905 | 13 | — | &self | 0 | 0 | `read_aloud_elapsed_in_chunk` | Audible time already spent inside the chunk being spoken. |
| 7907–7912 | 6 | — | &self | 0 | 1 | `read_aloud_running_anchor` | The still-growing part of the in-chunk position, or `None` while the session is paused. |
| 7914–7922 | 9 | — | &mut self | 0 | 0 | `pause_read_aloud_clock` | Freeze the in-chunk clock at the moment the user pauses. |
| 7924–7935 | 12 | — | &mut self | 0 | 0 | `reset_read_aloud_clock` | Drop the in-chunk position. Chunk transitions, completion, stop, seeks **and a resume** all |
| 7937–7982 | 46 | — | &self | 3 | 1 | `estimate_read_aloud_offset` | The source offset Read Aloud is most likely speaking right now. |
| 7984–7996 | 13 | — | &mut self | 1 | 1 | `update_read_aloud_offset` | Refresh the cached estimate and report whether the highlighted *offset* changed. |
| 7998–8025 | 28 | — | &mut self | 2 | 6 | `drain_open_requests` | Route file-open requests delivered by the operating system. |
| 8027–8075 | 49 | — | &mut self | 5 | 4 | `spawn_import_external_paths` | Import external paths into the live managed workspace without taking a second vault lock. |
| 8077–8082 | 6 | — | &mut self | 0 | 0 | `open_read_aloud_panel` | — |
| 8084–8088 | 5 | — | &mut self | 0 | 0 | `toggle_read_aloud_panel` | — |
| 8090–8099 | 10 | — | &mut self | 0 | 0 | `close_read_aloud_panel` | — |
| 8101–8107 | 7 | — | &mut self | 0 | 0 | `minimize_read_aloud_panel` | — |
| 8109–8119 | 11 | — | &mut self | 1 | 1 | `jump_to_current_read_aloud_chunk` | — |
| 8121–8126 | 6 | — | &mut self | 0 | 0 | `open_read_aloud_settings` | — |
| 8128–8131 | 4 | — | &mut self | 0 | 0 | `close_read_aloud_settings` | — |
| 8133–8154 | 22 | — | &mut self | 2 | 1 | `configure_read_aloud_plugin` | — |
| 8156–8173 | 18 | — | &self | 8 | 3 | `read_aloud_status_label` | — |
| 8175–8243 | 69 | — | &self | 18 | 4 | `read_aloud_buffer_debug_line` | — |
| 8245–8254 | 10 | — | &self | 1 | 1 | `read_aloud_buffer_state_color` | — |
| 8256–8265 | 10 | — | &self | 6 | 1 | `read_aloud_segment_state_color` | — |
| 8267–8295 | 29 | — | &self | 16 | 2 | `read_aloud_timeline_bucket_color` | — |
| 8297–8347 | 51 | — | &self | 8 | 4 | `read_aloud_recording_debug_line` | — |
| 8349–8366 | 18 | — | &mut self | 1 | 2 | `start_read_aloud_plan` | — |
| 8368–8394 | 27 | — | &mut self | 5 | 3 | `approve_pending_tts_consent` | — |
| 8396–8399 | 4 | — | &mut self | 0 | 0 | `cancel_pending_tts_consent` | — |
| 8401–8447 | 47 | — | &mut self | 2 | 1 | `ensure_current_read_aloud_visible` | — |
| 8449–8465 | 17 | — | &self | 0 | 1 | `read_aloud_targets_active_document` | Whether Read Aloud is engaged on the note on screen. |
| 8467–8480 | 14 | — | &self | 0 | 0 | `read_aloud_is_audible` | Whether the voice is coming out of the speakers right now. |
| 8482–8499 | 18 | — | &self | 0 | 0 | `read_aloud_session_active` | Whether a Read Aloud session is live at all, on any note. |
| 8501–8507 | 7 | — | &self | 0 | 1 | `file_id_for_document` | The file a document belongs to, for navigation back to the spoken note. |
| 8509–8538 | 30 | — | &mut self | 1 | 2 | `follow_read_aloud_position` | Go to the position the voice is reading, opening the spoken note if it is not on screen. |
| 8540–8571 | 32 | — | &mut self | 1 | 1 | `reveal_spoken_document` | Put the reader in front of the note Read Aloud is speaking. |
| 8573–8601 | 29 | — | &mut self | 3 | 2 | `reveal_read_aloud_file` | Put the reader in front of a note Read Aloud is speaking, without destroying a tab. |
| 8603–8615 | 13 | — | &mut self | 0 | 1 | `queue_read_aloud_window` | — |
| 8617–8641 | 25 | — | &mut self | 2 | 3 | `prefetch_read_aloud_following` | — |
| 8643–8698 | 56 | — | &mut self | 7 | 3 | `dispatch_read_aloud_segment` | — |
| 8700–8709 | 10 | — | &self | 0 | 1 | `vault_display_name` | The vault's folder name, for the media session's album line. |
| 8711–8749 | 39 | — | &mut self | 9 | 4 | `drain_media_session_events` | Apply the transport commands the OS media session delivered since the last frame. |
| 8751–8808 | 58 | — | &self | 4 | 3 | `sync_media_session` | Mirror the read-aloud state into the OS media session. |
| 8810–8887 | 78 | — | &mut self | 12 | 4 | `toggle_read_aloud` | — |
| 8889–8933 | 45 | — | &self | 3 | 2 | `build_read_aloud_recording_request` | — |
| 8935–8940 | 6 | — | &mut self | 0 | 0 | `start_read_aloud_render_job` | — |
| 8942–8951 | 10 | — | &mut self | 3 | 3 | `start_next_read_aloud_render` | — |
| 8953–8965 | 13 | — | &mut self | 1 | 1 | `enqueue_read_aloud_recording` | — |
| 8967–8970 | 4 | — | &self | 0 | 0 | `read_aloud_render_count` | — |
| 8972–9001 | 30 | — | &self | 4 | 1 | `read_aloud_render_queue_lines` | — |
| 9003–9060 | 58 | — | &mut self | 7 | 2 | `toggle_read_aloud_recording` | — |
| 9062–9080 | 19 | — | &mut self | 0 | 1 | `cancel_read_aloud_render` | Stop the active render-to-file job. |
| 9082–9091 | 10 | — | &mut self | 1 | 2 | `clear_read_aloud_render_queue` | — |
| 9093–9113 | 21 | — | &mut self | 2 | 1 | `seek_read_aloud_to` | — |
| 9115–9149 | 35 | — | &mut self | 4 | 5 | `move_read_aloud` | — |
| 9151–9158 | 8 | — | &mut self | 0 | 0 | `stop_read_aloud` | — |
| 9160–9196 | 37 | — | &mut self | 2 | 2 | `refresh_read_aloud_after_document_change` | — |
| 9198–9218 | 21 | — | &self | 0 | 1 | `read_aloud_highlights` | Whether the editor should paint the Read Aloud highlight for `document_id` at `revision`. |
| 9220–9237 | 18 | — | &mut self | 1 | 1 | `keep_read_aloud_plan_after_document_change` | — |
| 9239–9242 | 4 | — | &mut self | 0 | 0 | `stop_read_aloud_after_document_change` | — |
| 9244–9251 | 8 | — | &mut self | 0 | 0 | `on_toggle_read_aloud` | — |
| 9252–9259 | 8 | — | &mut self | 0 | 0 | `on_read_aloud_previous` | — |
| 9260–9262 | 3 | — | &mut self | 0 | 0 | `on_read_aloud_next` | — |
| 9263–9270 | 8 | — | &mut self | 0 | 0 | `on_read_aloud_previous_paragraph` | — |
| 9271–9278 | 8 | — | &mut self | 0 | 0 | `on_read_aloud_next_paragraph` | — |
| 9279–9281 | 3 | — | &mut self | 0 | 0 | `on_stop_read_aloud` | — |
| 9282–9289 | 8 | — | &mut self | 0 | 0 | `on_toggle_read_aloud_follow` | — |
| 9291–9315 | 25 | — | &mut self | 5 | 1 | `plugin_transform_preflight` | — |
| 9317–9353 | 37 | — | &mut self | 2 | 1 | `open_plugin_command_picker_or_run` | — |
| 9355–9363 | 9 | — | &self | 0 | 0 | `active_document_file_name` | Full file name -- extension included -- of the document a plugin transform would run against. |
| 9365–9433 | 69 | — | &mut self | 6 | 4 | `reload_plugin_catalog` | — |
| 9435–9483 | 49 | — | &mut self | 3 | 2 | `run_plugin_command` | — |
| 9485–9592 | 108 | — | &mut self | 11 | 5 | `apply_plugin_result` | 1 await |
| 9594–9603 | 10 | — | &mut self | 1 | 1 | `record_plugin_fault` | — |
| 9605–9611 | 7 | — | &mut self | 1 | 1 | `cancel_transform_preview` | — |
| 9613–9652 | 40 | — | &mut self | 7 | 4 | `apply_transform_preview` | — |
| 9654–10108 | 455 | — | &mut self | 58 | 7 | `apply_event` | — |
| 10110–10182 | 73 | — | &mut self | 8 | 3 | `apply_reconciled_vault` | — |
| 10184–10200 | 17 | — | &self | 1 | 3 | `request_external_observation` | — |
| 10202–10225 | 24 | — | &self | 0 | 1 | `revalidate_active_document_on_activation` | Re-check the open document against disk when this window regains focus. |
| 10227–10275 | 49 | — | &mut self | 4 | 3 | `reload_document_preserving_view` | — |
| 10277–10311 | 35 | — | &self | 9 | 3 | `revalidate_loaded_documents_from_hints` | — |
| 10313–10406 | 94 | — | &mut self | 13 | 7 | `handle_external_deltas` | — |
| 10408–10619 | 212 | — | &mut self | 33 | 8 | `reindex_vault_deltas` | — |
| 10621–10658 | 38 | — | &self | 2 | 4 | `expected_search_index_files` | — |
| 10660–10888 | 229 | — | &mut self | 20 | 8 | `maybe_reconcile_index_health` | — |
| 10890–10925 | 36 | — | &mut self | 2 | 5 | `ensure_note_loaded` | — |
| 10927–10977 | 51 | — | &mut self | 6 | 2 | `navigate_to_file` | — |
| 10979–10982 | 4 | — | &mut self | 0 | 0 | `spawn_open_note` | — |
| 10984–10996 | 13 | — | &mut self | 0 | 0 | `open_empty_tab` | — |
| 10998–11029 | 32 | — | &mut self | 4 | 2 | `activate_tab_flow` | — |
| 11031–11069 | 39 | — | &mut self | 4 | 2 | `navigate_history` | — |
| 11071–11102 | 32 | — | &mut self | 3 | 2 | `capture_active_view_state` | — |
| 11104–11157 | 54 | — | &mut self | 5 | 1 | `capture_live_view_state_if_changed` | — |
| 11159–11207 | 49 | — | &mut self | 1 | 2 | `restore_active_view_state` | — |
| 11209–11239 | 31 | — | &mut self | 5 | 2 | `on_tree_click` | — |
| 11241–11254 | 14 | — | &mut self | 2 | 1 | `toggle_tree_folder` | — |
| 11256–11271 | 16 | — | &mut self | 3 | 2 | `on_tree_double_click` | — |
| 11273–11279 | 7 | — | &mut self | 0 | 0 | `open_context_menu` | — |
| 11281–11295 | 15 | — | &mut self | 1 | 1 | `open_tree_context_menu` | — |
| 11297–11328 | 32 | — | &mut self | 3 | 3 | `toggle_task_checkbox_at` | — |
| 11330–11369 | 40 | — | &mut self | 6 | 5 | `begin_editor_selection` | — |
| 11371–11408 | 38 | — | &mut self | 6 | 3 | `begin_editor_click_selection` | — |
| 11410–11432 | 23 | — | &mut self | 3 | 1 | `extend_editor_selection` | — |
| 11434–11437 | 4 | — | &mut self | 0 | 0 | `end_editor_selection` | — |
| 11439–11448 | 10 | — | &self | 0 | 0 | `editor_drag_autoscroll_velocity` | Signed pixels per autoscroll tick for a pointer at `pointer_y`, or `None` while the pointer |
| 11450–11489 | 40 | — | &mut self | 3 | 5 | `update_editor_drag_autoscroll` | 1 await · Start, retarget or stop the edge-autoscroll that belongs to the current drag-selection. |
| 11491–11525 | 35 | — | &mut self | 3 | 1 | `tick_editor_drag_autoscroll` | One autoscroll tick. Returns whether the task should keep running. |
| 11527–11529 | 3 | — | &mut self | 0 | 0 | `stop_editor_drag_autoscroll` | — |
| 11531–11550 | 20 | — | &mut self | 0 | 2 | `extend_editor_selection_to_pointer` | Extend the drag-selection to the row under `pointer`, falling back to the closest painted row |
| 11552–11863 | 312 | — | &mut self | 53 | 5 | `on_key_down` | — |
| 11865–11883 | 19 | — | &self | 0 | 0 | `editor_accepts_platform_input` | — |
| 11885–11892 | 8 | — | &mut self | 1 | 1 | `finish_ime_composition` | — |
| 11894–11910 | 17 | — | &mut self | 2 | 1 | `rebase_spellcheck_cache_after_edit` | — |
| 11912–11936 | 25 | — | &mut self | 0 | 0 | `platform_edit_applied` | — |
| 11938–11955 | 18 | — | &mut self | 1 | 1 | `capture_edit_scroll_anchor` | Remember the content the viewport's top edge is over, so the next frame can put it back. |
| 11957–11974 | 18 | — | &mut self | 1 | 1 | `sync_reveal_to_active_cursor` | — |
| 11976–11996 | 21 | — | &mut self | 0 | 1 | `queue_active_caret_reveal_after_layout` | — |
| 11998–12005 | 8 | — | &mut self | 0 | 0 | `cancel_pending_caret_reveal` | — |
| 12007–12046 | 40 | — | &self | 1 | 1 | `active_caret_is_far_offscreen` | — |
| 12048–12092 | 45 | — | &mut self | 4 | 7 | `animate_far_offscreen_enter_to_caret` | 1 await |
| 12094–12104 | 11 | — | &mut self | 0 | 0 | `ensure_active_caret_visible` | Keep keyboard-driven caret navigation inside the editor viewport. The paint-ready |
| 12106–12114 | 9 | — | &mut self | 0 | 0 | `ensure_active_caret_visible_after_edit` | Deferred finish for an edit-driven reveal. |
| 12116–12217 | 102 | — | &mut self | 10 | 7 | `reveal_active_caret` | — |
| 12219–12292 | 74 | — | &mut self | 4 | 4 | `move_vertical_caret_visual` | Move the caret by one *shaped visual row*, rather than one source line. The cache is |
| 12294–12310 | 17 | — | &mut self | 2 | 3 | `begin_rename_selected` | — |
| 12312–12351 | 40 | — | &mut self | 3 | 2 | `begin_rename_on` | — |
| 12353–12475 | 123 | — | &mut self | 29 | 5 | `handle_rename_key` | — |
| 12477–12486 | 10 | — | &self | 0 | 1 | `copy_rename_selection` | — |
| 12488–12498 | 11 | — | &mut self | 0 | 3 | `cut_rename_selection` | — |
| 12500–12510 | 11 | — | &mut self | 0 | 1 | `paste_rename_clipboard` | — |
| 12512–12519 | 8 | — | &mut self | 0 | 1 | `select_all_rename` | — |
| 12521–12557 | 37 | — | &self | 6 | 7 | `default_rename_stem` | — |
| 12559–12589 | 31 | — | &mut self | 2 | 1 | `focus_editor_body_start` | Put the caret at the start of the note body and bring the viewport with it. |
| 12591–12685 | 95 | — | &mut self | 10 | 2 | `commit_rename` | — |
| 12687–12760 | 74 | — | &mut self | 6 | 5 | `begin_file_operation` | — |
| 12762–12776 | 15 | — | &mut self | 2 | 2 | `advance_pending_file_operation` | — |
| 12778–12788 | 11 | — | &mut self | 1 | 1 | `cancel_pending_file_operation_for` | — |
| 12790–12809 | 20 | — | &mut self | 0 | 1 | `arm_pending_rename_preview` | Arm the optimistic name a rename shows until its reconcile lands. |
| 12811–12924 | 114 | — | &mut self | 14 | 6 | `spawn_file_operation` | — |
| 12926–12961 | 36 | — | &mut self | 3 | 1 | `dispatch_git_rename_operation` | — |
| 12963–12976 | 14 | — | &mut self | 1 | 5 | `begin_move` | 1 await |
| 12978–13016 | 39 | — | &mut self | 3 | 3 | `finish_move_destination` | — |
| 13018–13039 | 22 | — | &mut self | 0 | 1 | `begin_trash` | — |
| 13041–13056 | 16 | — | &mut self | 1 | 2 | `reveal_in_file_manager` | — |
| 13058–13067 | 10 | — | &mut self | 0 | 0 | `on_rename_selected` | — |
| 13069–13080 | 12 | — | &mut self | 3 | 1 | `handle_search_key` | — |
| 13082–13152 | 71 | — | &mut self | 14 | 2 | `handle_global_search_key` | — |
| 13154–13156 | 3 | — | &self | 0 | 0 | `vault_switcher_accepts_platform_input` | — |
| 13158–13164 | 7 | — | &self | 1 | 1 | `normalized_vault_switcher_utf16_range` | — |
| 13166–13178 | 13 | — | &self | 1 | 2 | `vault_switcher_caret_utf16` | — |
| 13180–13187 | 8 | — | &mut self | 0 | 0 | `set_vault_switcher_selection` | — |
| 13189–13236 | 48 | — | &mut self | 4 | 2 | `replace_vault_switcher_text` | — |
| 13238–13332 | 95 | — | &mut self | 16 | 9 | `handle_vault_switcher_key` | — |
| 13334–13336 | 3 | — | &self | 0 | 0 | `search_accepts_platform_input` | — |
| 13338–13347 | 10 | — | &self | 0 | 0 | `search_captures_keyboard` | Whether the search surface currently owns the keyboard. |
| 13349–13355 | 7 | — | &self | 1 | 1 | `normalized_search_input_utf16_range` | — |
| 13357–13369 | 13 | — | &self | 1 | 2 | `search_input_caret_utf16` | — |
| 13371–13378 | 8 | — | &mut self | 0 | 0 | `set_search_input_selection` | — |
| 13380–13403 | 24 | — | &self | 2 | 2 | `search_input_utf16_for_point` | — |
| 13405–13446 | 42 | — | &mut self | 4 | 6 | `begin_search_input_pointer` | — |
| 13448–13455 | 8 | — | &self | 0 | 0 | `search_input_word_utf16` | The UTF-16 range of the word under `caret_utf16` in the sidebar search field. |
| 13457–13477 | 21 | — | &mut self | 2 | 1 | `update_search_input_drag` | Extend the sidebar search selection while the left button is held. |
| 13479–13481 | 3 | — | &mut self | 0 | 0 | `end_search_input_drag` | — |
| 13495–13501 | 7 | — | &self | 2 | 1 | `filter_field` | The field `target` names. |
| 13503–13508 | 6 | — | &mut self | 2 | 1 | `filter_field_mut` | — |
| 13510–13519 | 10 | — | &self | 0 | 1 | `active_filter_target` | Which filter owns the keyboard, if either. |
| 13521–13523 | 3 | — | &self | 0 | 0 | `filter_accepts_platform_input` | — |
| 13525–13535 | 11 | — | &self | 0 | 0 | `sidebar_filter_folded` | The sidebar filter's query in the one form both sidebar views compare against: trimmed and |
| 13537–13540 | 4 | — | &self | 0 | 0 | `filter_bounds_for` | Where `target`'s text was painted, for point-to-offset mapping. |
| 13542–13576 | 35 | — | &self | 2 | 2 | `filter_utf16_for_point` | The UTF-16 offset under `point` in `target`'s field, by walking the query at the size it was |
| 13578–13593 | 16 | — | &mut self | 1 | 1 | `focus_filter` | Give one filter the keyboard and take it away from every other text surface. |
| 13595–13604 | 10 | — | &mut self | 1 | 1 | `release_filter_fields` | Take the keyboard away from both filter fields. |
| 13606–13647 | 42 | — | &mut self | 4 | 6 | `begin_filter_pointer` | — |
| 13649–13671 | 23 | — | &mut self | 2 | 1 | `update_filter_drag` | Extend `target`'s selection while the left button is held. |
| 13673–13675 | 3 | — | &mut self | 0 | 0 | `end_filter_drag` | — |
| 13677–13679 | 3 | — | &mut self | 0 | 0 | `move_filter_caret` | — |
| 13681–13684 | 4 | — | &mut self | 0 | 0 | `move_filter_caret_to_edge` | — |
| 13686–13698 | 13 | — | &mut self | 0 | 0 | `replace_filter_text` | — |
| 13700–13706 | 7 | — | &mut self | 1 | 1 | `delete_filter_text` | — |
| 13708–13715 | 8 | — | &mut self | 1 | 1 | `clear_filter` | The cross on the right of a field: empty it, keep the keyboard. |
| 13717–13766 | 50 | — | &mut self | 10 | 2 | `handle_filter_key` | — |
| 13768–13774 | 7 | — | &self | 0 | 1 | `copy_filter_selection` | — |
| 13776–13783 | 8 | — | &mut self | 0 | 1 | `cut_filter_selection` | — |
| 13785–13793 | 9 | — | &mut self | 1 | 1 | `paste_filter_clipboard` | — |
| 13795–13798 | 4 | — | &mut self | 0 | 0 | `select_all_filter` | — |
| 13800–13817 | 18 | — | &self | 1 | 3 | `search_input_adjacent_caret_utf16` | — |
| 13819–13843 | 25 | — | &mut self | 5 | 3 | `move_search_input_caret` | — |
| 13845–13860 | 16 | — | &mut self | 3 | 2 | `move_search_input_caret_to_edge` | — |
| 13862–13878 | 17 | — | &mut self | 3 | 2 | `search_query_mutated` | — |
| 13880–13890 | 11 | — | &mut self | 2 | 2 | `apply_search_input_history` | — |
| 13892–13943 | 52 | — | &mut self | 5 | 3 | `replace_search_input_text` | — |
| 13945–13963 | 19 | — | &mut self | 2 | 3 | `delete_search_input_text` | — |
| 13965–14075 | 111 | — | &mut self | 22 | 4 | `handle_spotlight_key` | — |
| 14077–14083 | 7 | — | &self | 3 | 1 | `current_search_len` | — |
| 14085–14104 | 20 | — | &mut self | 2 | 1 | `move_global_search_selection` | Move the sidebar search selection by `delta`, loading the page it lands on. |
| 14106–14125 | 20 | — | &mut self | 0 | 0 | `close_spotlight` | — |
| 14127–14137 | 11 | — | &mut self | 0 | 0 | `invalidate_search_dispatch` | — |
| 14139–14152 | 14 | — | &mut self | 3 | 2 | `search_as_typed` | — |
| 14154–14168 | 15 | — | &mut self | 3 | 2 | `accept_search_suggestion` | — |
| 14170–14186 | 17 | — | &mut self | 3 | 2 | `search_options_changed` | — |
| 14188–14193 | 6 | — | &mut self | 0 | 0 | `toggle_loose_search` | — |
| 14195–14198 | 4 | — | &mut self | 0 | 0 | `toggle_regex_search` | — |
| 14200–14203 | 4 | — | &mut self | 0 | 0 | `toggle_search_case` | — |
| 14205–14208 | 4 | — | &mut self | 0 | 0 | `toggle_search_whole_word` | — |
| 14210–14219 | 10 | — | &self | 0 | 0 | `is_temporary_workspace` | Whether this window's workspace is InkVault's managed Temporary-files workspace. |
| 14221–14257 | 37 | — | &self | 0 | 4 | `external_entry_statuses` | The managed external entries as `path -> (effective status, virtual display name)`. |
| 14259–14292 | 34 | — | &mut self | 4 | 2 | `reobserve_external_existence_if_stale` | Re-check that the mirrors and their external sources still exist, at most once per `floor`. |
| 14294–14300 | 7 | — | &self | 0 | 1 | `external_display_name_for_path` | — |
| 14302–14306 | 5 | — | &self | 0 | 0 | `display_name_for_path` | — |
| 14308–14319 | 12 | — | &self | 0 | 3 | `document_language_for_path` | — |
| 14321–14326 | 6 | — | &self | 0 | 1 | `display_name_for_search_path` | — |
| 14328–14338 | 11 | — | &self | 1 | 2 | `display_path_item_detail` | — |
| 14340–14375 | 36 | — | &mut self | 3 | 3 | `refresh_external_quick_open_items` | — |
| 14377–14527 | 151 | — | &mut self | 12 | 5 | `refresh_spotlight_fast` | — |
| 14529–14571 | 43 | — | &mut self | 5 | 2 | `refresh_global_search_fast` | — |
| 14573–14581 | 9 | — | &mut self | 0 | 0 | `enter_spotlight_scope` | — |
| 14583–14611 | 29 | — | &mut self | 0 | 1 | `enter_current_file_spotlight_scope` | — |
| 14613–14622 | 10 | — | &mut self | 0 | 0 | `leave_spotlight_scope` | — |
| 14624–14662 | 39 | — | &mut self | 11 | 2 | `execute_spotlight_command` | — |
| 14664–14776 | 113 | — | &mut self | 14 | 5 | `activate_search_selection` | — |
| 14778–14827 | 50 | — | &mut self | 3 | 3 | `apply_pending_search_jump` | — |
| 14829–14958 | 130 | — | &mut self | 15 | 5 | `maybe_dispatch_search` | — |
| 14960–15098 | 139 | — | &mut self | 16 | 9 | `apply_search_result` | — |
| 15100–15145 | 46 | — | &mut self | 3 | 2 | `maybe_dispatch_search_highlights` | — |
| 15147–15174 | 28 | — | &mut self | 2 | 1 | `apply_search_highlight_result` | — |
| 15176–15184 | 9 | — | &mut self | 0 | 0 | `clear_spellcheck_pass` | Forget the last spell-check pass: its misspelled ranges and the corrections it warmed. |
| 15186–15246 | 61 | — | &mut self | 5 | 2 | `maybe_dispatch_spellcheck` | — |
| 15248–15289 | 42 | — | &mut self | 5 | 2 | `apply_spellcheck_result` | — |
| 15291–15305 | 15 | — | &self | 0 | 0 | `active_caret_popup_anchor` | — |
| 15307–15347 | 41 | — | &self | 3 | 2 | `spell_suggestion_request_at` | Build a suggestion request for the misspelled range containing `offset`. |
| 15349–15381 | 33 | — | &mut self | 1 | 1 | `request_spell_suggestions` | — |
| 15383–15416 | 34 | — | &mut self | 1 | 1 | `request_context_menu_spelling` | Attach the corrections for the misspelled word under the pointer to the open editor context |
| 15418–15425 | 8 | — | &mut self | 0 | 0 | `apply_spell_suggestion_result` | Route one worker answer to the surface that asked for it. |
| 15427–15481 | 55 | — | &mut self | 5 | 3 | `apply_spell_popup_result` | Deliver a suggestion answer to the caret-anchored `Alt+Enter` popup. |
| 15483–15501 | 19 | — | &mut self | 0 | 1 | `apply_selected_spell_suggestion` | — |
| 15503–15524 | 22 | — | &mut self | 0 | 1 | `apply_context_menu_spelling` | Apply one correction chosen from the editor's right-click menu. |
| 15526–15565 | 40 | — | &mut self | 4 | 1 | `replace_spelling` | Replace `word` at `source_range` with `replacement`, refusing a stale target. |
| 15567–15600 | 34 | — | &mut self | 7 | 3 | `handle_spell_suggestion_key` | — |
| 15602–15611 | 10 | — | &mut self | 0 | 0 | `clear_search_highlights` | — |
| 15613–15622 | 10 | — | &mut self | 0 | 0 | `open_find_in_file` | — |
| 15624–15635 | 12 | — | &mut self | 0 | 0 | `open_find_replace` | `Cmd+Alt+F`: open the bar with the replace row expanded. |
| 15637–15643 | 7 | — | &mut self | 1 | 1 | `toggle_find_replace_row` | — |
| 15645–15655 | 11 | — | &mut self | 1 | 1 | `close_find_in_file` | — |
| 15657–15670 | 14 | — | &mut self | 0 | 0 | `find_query_mutated` | A query edit invalidates the match set. A replacement edit does not: the replacement text |
| 15672–15727 | 56 | — | &mut self | 14 | 4 | `handle_find_key` | — |
| 15729–15759 | 31 | — | &mut self | 1 | 1 | `replace_active_find_match` | Replace the active match with the replacement text, as one undoable step. |
| 15761–15818 | 58 | — | &mut self | 5 | 2 | `replace_active_find_match_and_navigate` | Replace the active match and step to the neighbouring one. |
| 15820–15825 | 6 | — | &self | 0 | 0 | `caret_offset_after_edit` | The active document's caret offset, for anchoring a reveal on the text an edit just wrote. |
| 15827–15849 | 23 | — | &mut self | 2 | 1 | `replace_all_find_matches` | Replace every match in the current match set, as one undoable step. |
| 15851–15874 | 24 | — | &self | 0 | 1 | `find_replacement_edits` | The edits that applying the replacement template to `ranges` would produce. |
| 15876–15978 | 103 | — | &mut self | 11 | 3 | `apply_find_replacement` | Apply the replacement template to `ranges` as one transaction on the active document, |
| 15980–15984 | 5 | — | &self | 0 | 0 | `find_accepts_platform_input` | Whether a keystroke or a paste in this bar belongs to the find fields rather than the note. |
| 15986–16006 | 21 | — | &self | 0 | 0 | `find_match_set_is_live_for` | Whether the find bar's match set is still a statement about the note on screen. |
| 16008–16018 | 11 | — | &self | 0 | 1 | `find_match_set_is_live` | [`Self::find_match_set_is_live_for`] against the live document and revision. |
| 16020–16033 | 14 | — | &self | 1 | 2 | `live_find_matches` | The find bar's match set, but only while it is still a statement about the note on screen. |
| 16035–16049 | 15 | — | &mut self | 1 | 1 | `paste_find_clipboard` | Paste into whichever find field has focus. |
| 16051–16058 | 8 | — | &mut self | 0 | 1 | `copy_find_selection` | Copy the focused find field's selection, if any. |
| 16060–16072 | 13 | — | &mut self | 1 | 1 | `cut_find_selection` | Cut the focused find field's selection, if any. |
| 16074–16081 | 8 | — | &mut self | 1 | 1 | `select_all_find` | `Cmd+A` inside the find bar selects the focused field's text, never the note's. |
| 16083–16090 | 8 | — | &mut self | 1 | 1 | `insert_find_text` | Insert `text` at the focused find field's caret. |
| 16092–16115 | 24 | — | &mut self | 3 | 2 | `replace_find_text` | Platform text replacement (typing, paste, IME) into the focused find field. |
| 16117–16130 | 14 | — | &mut self | 1 | 1 | `set_find_options` | — |
| 16132–16165 | 34 | — | &mut self | 3 | 2 | `maybe_dispatch_find` | — |
| 16167–16229 | 63 | — | &mut self | 7 | 3 | `apply_find_result` | — |
| 16231–16253 | 23 | — | &self | 2 | 2 | `resolve_find_reveal_anchor` | Resolve a [`FindRevealAnchor`] against the match set that just arrived. |
| 16255–16268 | 14 | — | &mut self | 0 | 0 | `clear_find_results` | — |
| 16270–16320 | 51 | — | &mut self | 6 | 3 | `navigate_find_match` | Step the active match one position and show it. |
| 16322–16339 | 18 | — | &mut self | 1 | 1 | `reveal_find_match` | The `Find` control: show the match the counter already names. |
| 16341–16345 | 5 | — | &mut self | 0 | 0 | `toggle_find_bar_width` | Toggle the bar between its standard width and the full width of the editor. |
| 16347–16386 | 40 | — | &mut self | 1 | 1 | `scroll_to_active_find_match` | Bring the active match into view, and leave the viewport alone when it is already there. |
| 16388–16413 | 26 | — | &mut self | 1 | 1 | `reveal_editor_source_offset` | Bring `offset` into view, centred, unless the row it sits on is already on screen. |
| 16415–16436 | 22 | — | &self | 0 | 1 | `editor_source_line_is_on_screen` | Whether the block holding `source_line` is inside the editor viewport, whole. |
| 16438–16492 | 55 | — | &mut self | 6 | 4 | `open_link_at` | Activate the link under `offset`, returning whether there was a link there at all. |
| 16494–16507 | 14 | — | &mut self | 1 | 1 | `on_open_link` | — |
| 16509–16511 | 3 | — | &mut self | 0 | 0 | `on_find_in_file` | — |
| 16513–16526 | 14 | — | &mut self | 1 | 2 | `on_toggle_find_replace` | — |
| 16528–16530 | 3 | — | &mut self | 0 | 0 | `on_open_settings` | — |
| 16532–16539 | 8 | — | &mut self | 0 | 0 | `on_open_vault_manager` | — |
| 16541–16545 | 5 | — | &mut self | 1 | 1 | `on_zoom_in` | — |
| 16547–16551 | 5 | — | &mut self | 1 | 1 | `on_zoom_out` | — |
| 16553–16557 | 5 | — | &mut self | 1 | 1 | `on_zoom_reset` | — |
| 16559–16589 | 31 | — | &self | 0 | 0 | `zoom_shortcut_targets_editor` | Whether `Cmd`+`=` / `-` / `0` is meant for the note text rather than the application shell. |
| 16591–16599 | 9 | — | &mut self | 0 | 0 | `step_editor_font_size` | Resize the note text by `delta` points. |
| 16601–16616 | 16 | — | &mut self | 1 | 1 | `set_editor_font_size` | — |
| 16618–16637 | 20 | — | &mut self | 1 | 2 | `toggle_reading_mode` | — |
| 16639–16655 | 17 | — | &mut self | 1 | 2 | `toggle_show_markdown_source` | — |
| 16657–16678 | 22 | — | &mut self | 1 | 2 | `toggle_read_only_mode` | Turn the global read-only lock on or off. |
| 16680–16693 | 14 | — | &mut self | 1 | 2 | `toggle_editor_width_mode` | — |
| 16695–16706 | 12 | — | &self | 0 | 0 | `editor_is_read_only` | Whether the editor refuses every change right now. |
| 16708–16720 | 13 | — | — | 0 | 1 | `keystroke_attempts_edit` | — |
| 16722–16738 | 17 | — | &mut self | 2 | 3 | `show_read_only_edit_notice` | The alert shown when a change is refused because the editor is locked. |
| 16740–16768 | 29 | — | &mut self | 4 | 3 | `step_git_history_preview` | — |
| 16770–16778 | 9 | — | &mut self | 0 | 0 | `reset_minimap_for_navigation` | — |
| 16780–16802 | 23 | — | &mut self | 2 | 2 | `apply_minimap_result` | — |
| 16804–16883 | 80 | — | &mut self | 9 | 3 | `maybe_dispatch_minimap` | — |
| 16885–16891 | 7 | — | &self | 0 | 0 | `minimap_effective_max_columns` | — |
| 16893–16914 | 22 | — | &self | 4 | 4 | `minimap_should_reserve` | — |
| 16916–16994 | 79 | — | &self | 2 | 1 | `minimap_viewport_rows` | The minimap band's rows: `(the row the viewport starts at, how many rows the viewport shows)`. |
| 16996–17008 | 13 | — | &self | 0 | 2 | `minimap_scroll_progress` | The editor scrollbar's own progress -- `0.0` at the top of the note, `1.0` at its bottom. |
| 17010–17021 | 12 | — | &self | 0 | 0 | `minimap_bottom_padding_units` | The editor's own bottom padding, in editor body rows. |
| 17023–17041 | 19 | — | &mut self | 1 | 1 | `scroll_editor_to_source_line` | — |
| 17043–17064 | 22 | — | &mut self | 1 | 1 | `scroll_editor_to_list_offset` | Put `offset` at the top of the viewport, exactly — block and pixel offset into that block. |
| 17066–17094 | 29 | — | &mut self | 0 | 0 | `scroll_editor_to_source_line_centred` | Scroll so the hit lands in the middle of the viewport rather than at its top edge. |
| 17096–17121 | 26 | — | &self | 1 | 1 | `centred_scroll_row_offset` | How much the centred pull-up has to be shortened so the hit's own **row** lands in the middle. |
| 17123–17137 | 15 | — | &self | 1 | 1 | `centre_editor_list_on_top` | Pull the viewport up by half its own height, so the row at its top edge lands in the middle. |
| 17139–17181 | 43 | — | &self | 1 | 1 | `editor_row_offset_in_block` | How far the visual row holding `offset` sits below the top of the block it is in, in pixels. |
| 17183–17204 | 22 | — | &self | 1 | 1 | `editor_block_for_offset` | The block that presents the source byte `offset`, and the source line the list addresses it |
| 17206–17211 | 6 | — | &mut self | 0 | 0 | `sync_editor_top_anchor` | Re-read the viewport's top row after a scroll moved it behind the anchor's back. |
| 17213–17224 | 12 | — | &mut self | 0 | 0 | `cancel_editor_scroll_tween` | Drop any in-flight editor scroll animation. |
| 17226–17237 | 12 | — | &mut self | 0 | 0 | `request_animated_editor_scroll` | Queue an animated move of the editor viewport to `target_source_line`. |
| 17239–17266 | 28 | — | &mut self | 1 | 1 | `request_animated_editor_scroll_to_offset` | Queue an animated move that lands `target` at the top of the viewport, exactly. |
| 17268–17276 | 9 | — | &mut self | 0 | 0 | `request_animated_editor_scroll_centred` | Queue an animated move that lands `target_source_line` in the middle of the viewport, with |
| 17278–17295 | 18 | — | &mut self | 1 | 1 | `request_editor_scroll_tween` | — |
| 17297–17375 | 79 | — | &mut self | 8 | 8 | `start_pending_editor_scroll_tween` | 1 await · Start the tween queued by [`Self::request_animated_editor_scroll`], if there is one. |
| 17377–17403 | 27 | — | &mut self | 2 | 2 | `scroll_editor_from_minimap_wheel` | — |
| 17405–17471 | 67 | — | &mut self | 2 | 1 | `page_editor_viewport` | Move the editor by one page — the step a reader expects from `PageUp`/`PageDown`. |
| 17473–17489 | 17 | — | &self | 0 | 1 | `editor_page_row_height` | The height of one line of body text, in pixels. |
| 17491–17508 | 18 | — | &self | 0 | 0 | `editor_page_metric_row_height` | The settings-derived estimate of one line's height, in pixels. |
| 17510–17531 | 22 | — | &self | 3 | 2 | `editor_measured_row_height` | The most common height among the item boxes the previous frame painted, in pixels. |
| 17533–17536 | 4 | — | &self | 0 | 0 | `editor_page_overlap_px` | How much of the previous screen a page turn keeps on screen, in pixels. |
| 17538–17546 | 9 | — | &self | 0 | 0 | `editor_page_step_px` | One page, in pixels: the distance the viewport top travels on a page turn. |
| 17548–17578 | 31 | — | &self | 1 | 1 | `editor_page_path` | The straight pixel line this turn travels, or `None` when it has no measured travel to make. |
| 17580–17591 | 12 | — | &self | 0 | 2 | `editor_pointer_rows_are_current` | Whether `editor_pointer_rows` describes the screen the reader is looking at. |
| 17593–17629 | 37 | — | &self | 4 | 3 | `editor_page_target` | The position one page away in `direction` (`> 0` is down), or `None` when there is no move. |
| 17631–17657 | 27 | — | &self | 1 | 1 | `editor_page_down_target` | The page down target: one screen on from the reader, as a content distance. |
| 17659–17696 | 38 | — | &self | 2 | 2 | `editor_page_metric_target` | A page step in the line metric, for when there is no measured frame to step from. |
| 17698–17714 | 17 | — | &self | 1 | 3 | `editor_page_base_line` | The source line the viewport top is on, for a step that has no measured frame to read. |
| 17716–17725 | 10 | — | &self | 0 | 2 | `editor_page_anchor_is_current` | Whether the last remembered page position is where the reader is. |
| 17727–17743 | 17 | — | &self | 1 | 1 | `editor_page_remembered_target` | The remembered position one page up, if the history still describes where the reader is. |
| 17745–17790 | 46 | — | &mut self | 6 | 3 | `record_editor_page_target` | Record where a page turn is taking the reader, so the way back is a position and not a guess. |
| 17792–17802 | 11 | — | &self | 0 | 1 | `editor_page_history_is_stale` | Whether the page history was built against geometry that no longer exists. |
| 17804–17821 | 18 | — | &mut self | 2 | 1 | `settle_editor_page_history` | Settle the page history once the turn in flight has landed. |
| 17823–17845 | 23 | — | &self | 2 | 1 | `editor_page_controls_enabled` | Which of the page controls can still move the viewport — the pair's enabled state. |
| 17847–17855 | 9 | — | &self | 0 | 0 | `minimap_band_scale` | The band's share of the panel, `H_slider / H_view`, from the one geometry the painter uses. |
| 17857–17870 | 14 | — | &self | 0 | 0 | `scrollbar_track_progress` | The scroll progress a press at `click_fraction` of a scrollbar-height column asks for. |
| 17872–17886 | 15 | — | &self | 0 | 0 | `minimap_band_geometry` | `(panel rows, the scrollbar's progress, band rows, map offset rows)` -- the one geometry. |
| 17888–17892 | 5 | — | &self | 0 | 1 | `minimap_total_rows` | — |
| 17894–17898 | 5 | — | &self | 0 | 1 | `minimap_pointer_ratio` | — |
| 17900–17954 | 55 | — | &mut self | 3 | 4 | `begin_minimap_gesture` | — |
| 17956–18000 | 45 | — | &mut self | 4 | 1 | `update_minimap_drag` | — |
| 18002–18016 | 15 | — | &mut self | 1 | 1 | `finish_minimap_gesture` | — |
| 18018–18027 | 10 | — | &self | 0 | 3 | `editor_is_historical_preview` | — |
| 18029–18056 | 28 | — | &self | 1 | 2 | `live_position_for_historical_offset` | — |
| 18058–18071 | 14 | — | &self | 2 | 2 | `current_editor_top_source_line` | — |
| 18073–18092 | 20 | — | &mut self | 1 | 1 | `close_git_preview` | — |
| 18094–18112 | 19 | — | &mut self | 0 | 0 | `reset_git_view_for_navigation` | — |
| 18114–18119 | 6 | — | &mut self | 1 | 1 | `schedule_git_status_refresh` | — |
| 18121–18161 | 41 | — | &mut self | 5 | 2 | `maybe_dispatch_git_changes` | — |
| 18163–18189 | 27 | — | &mut self | 3 | 2 | `maybe_auto_commit_git` | — |
| 18191–18215 | 25 | — | &mut self | 3 | 3 | `set_git_change_staged` | — |
| 18217–18236 | 20 | — | &mut self | 2 | 1 | `commit_git_staged` | — |
| 18238–18257 | 20 | — | &mut self | 2 | 1 | `commit_git_all` | — |
| 18259–18285 | 27 | — | &mut self | 2 | 1 | `commit_git_change` | — |
| 18287–18335 | 49 | — | &mut self | 5 | 2 | `maybe_dispatch_git_status` | — |
| 18337–18714 | 378 | — | &mut self | 51 | 8 | `apply_git_result` | — |
| 18716–18737 | 22 | — | &mut self | 2 | 1 | `initialize_git_repo` | — |
| 18739–18754 | 16 | — | &mut self | 1 | 1 | `restore_git_rename_edit` | — |
| 18756–18781 | 26 | — | &mut self | 1 | 2 | `dispatch_git_commit` | — |
| 18783–18835 | 53 | — | &mut self | 5 | 2 | `request_git_commit` | — |
| 18837–18859 | 23 | — | &mut self | 2 | 2 | `advance_pending_git_commit` | — |
| 18861–18902 | 42 | — | &mut self | 5 | 3 | `request_git_history` | — |
| 18904–18913 | 10 | — | &mut self | 1 | 2 | `toggle_git_history` | — |
| 18915–18964 | 50 | — | &mut self | 2 | 3 | `request_git_preview` | — |
| 18966–19023 | 58 | — | &mut self | 3 | 3 | `restore_git_preview` | — |
| 19025–19046 | 22 | — | &mut self | 2 | 2 | `maybe_autosave` | — |
| 19048–19097 | 50 | — | &mut self | 2 | 2 | `queue_save` | — |
| 19099–19377 | 279 | — | &mut self | 31 | 8 | `apply_save_result` | — |
| 19379–19470 | 92 | — | &mut self | 9 | 4 | `request_vault_switch` | — |
| 19472–19486 | 15 | — | &mut self | 2 | 2 | `advance_pending_vault_switch` | — |
| 19488–19498 | 11 | — | &mut self | 1 | 1 | `cancel_pending_vault_switch_for` | — |
| 19500–19574 | 75 | — | &mut self | 4 | 7 | `spawn_workspace_switch` | 1 await |
| 19576–19589 | 14 | — | &mut self | 1 | 5 | `begin_open_vault` | 1 await |
| 19591–19593 | 3 | — | &mut self | 0 | 0 | `on_open_vault` | — |
| 19595–19615 | 21 | — | &mut self | 3 | 2 | `ensure_manual_tree_order_seeded` | — |
| 19617–19637 | 21 | — | &mut self | 3 | 2 | `ensure_manual_flat_file_order_seeded` | — |
| 19639–19677 | 39 | — | &mut self | 6 | 2 | `rewrite_vault_metadata_path_prefix` | — |
| 19679–19708 | 30 | — | &mut self | 3 | 2 | `remove_vault_metadata_path_prefix` | — |
| 19710–19762 | 53 | — | &mut self | 1 | 5 | `place_manual_tree_path_after` | — |
| 19764–19798 | 35 | — | &mut self | 2 | 3 | `place_manual_flat_file_path_after` | — |
| 19800–19826 | 27 | — | &mut self | 4 | 4 | `reconcile_manual_created_paths` | — |
| 19828–19840 | 13 | — | &mut self | 0 | 0 | `begin_tree_drag_candidate` | — |
| 19842–19858 | 17 | — | &mut self | 3 | 1 | `update_tree_drag` | — |
| 19860–19960 | 101 | — | &mut self | 12 | 4 | `finish_tree_drag` | — |
| 19962–19970 | 9 | — | &mut self | 2 | 1 | `persist_vault_metadata` | — |
| 19972–19998 | 27 | — | &mut self | 0 | 3 | `persist_vault_presentation` | — |
| 20000–20010 | 11 | — | &mut self | 1 | 1 | `persist_app_settings` | — |
| 20012–20020 | 9 | — | &mut self | 1 | 1 | `set_sidebar_visible` | — |
| 20022–20037 | 16 | — | &mut self | 1 | 1 | `show_file_tree` | — |
| 20039–20045 | 7 | — | &mut self | 0 | 0 | `show_flat_files` | — |
| 20047–20071 | 25 | — | &mut self | 3 | 2 | `enter_sidebar_file_view` | What showing a file panel means for the list's scroll: follow centres, otherwise the reader's |
| 20073–20082 | 10 | — | &mut self | 1 | 1 | `show_git_changes` | — |
| 20084–20116 | 33 | — | &mut self | 4 | 3 | `set_sidebar_sort` | — |
| 20118–20120 | 3 | — | &mut self | 0 | 0 | `toggle_sidebar` | — |
| 20122–20129 | 8 | — | &mut self | 0 | 0 | `on_toggle_editor_focus` | — |
| 20131–20133 | 3 | — | &mut self | 0 | 0 | `on_toggle_sidebar` | — |
| 20135–20151 | 17 | — | &mut self | 1 | 1 | `toggle_vault_switcher` | — |
| 20153–20197 | 45 | — | &mut self | 2 | 5 | `begin_file_tooltip` | 1 await |
| 20199–20220 | 22 | — | &mut self | 1 | 1 | `attach_file_tooltip_preview` | Attach a hover preview to the tooltip `generation` belongs to. |
| 20222–20237 | 16 | — | &mut self | 2 | 1 | `end_file_tooltip` | — |
| 20239–20287 | 49 | — | &mut self | 0 | 4 | `begin_search_result_tooltip` | 1 await · Show the hover card for a sidebar search result. |
| 20289–20415 | 127 | — | &self | 8 | 5 | `render_file_tooltip_overlay` | — |
| 20417–20426 | 10 | — | &mut self | 1 | 1 | `close_vault_switcher` | — |
| 20428–20435 | 8 | — | &mut self | 0 | 0 | `open_known_vault` | — |
| 20437–20450 | 14 | — | &mut self | 0 | 4 | `open_vault_manager` | — |
| 20452–20477 | 26 | — | &mut self | 1 | 4 | `open_settings` | — |
| 20479–20485 | 7 | — | &mut self | 1 | 1 | `close_settings` | — |
| 20487–20490 | 4 | — | &mut self | 0 | 0 | `begin_sidebar_resize` | — |
| 20492–20502 | 11 | — | &self | 0 | 0 | `sidebar_resize_owns_cursor` | True while the sidebar resize affordance owns the pointer cursor: the pointer is inside the |
| 20504–20516 | 13 | — | &mut self | 2 | 1 | `update_sidebar_resize` | — |
| 20518–20525 | 8 | — | &mut self | 1 | 1 | `end_sidebar_resize` | — |
| 20527–20536 | 10 | — | &self | 0 | 0 | `right_pane_visible` | Whether the right pane is showing. |
| 20538–20540 | 3 | — | &mut self | 0 | 0 | `toggle_right_pane` | — |
| 20542–20560 | 19 | — | &mut self | 2 | 2 | `set_right_pane_visible` | — |
| 20562–20569 | 8 | — | &mut self | 0 | 0 | `request_outline_center` | Ask the outline to bring the caret's heading into the middle of the pane. |
| 20571–20585 | 15 | — | &mut self | 1 | 1 | `set_right_pane_mode` | Switch the pane's mode. |
| 20587–20595 | 9 | — | &mut self | 0 | 0 | `begin_right_pane_resize` | — |
| 20597–20601 | 5 | — | &self | 0 | 0 | `right_pane_resize_owns_cursor` | See `sidebar_resize_owns_cursor` — the pane's band straddles the seam, so half of it lies over |
| 20603–20617 | 15 | — | &mut self | 2 | 1 | `update_right_pane_resize` | — |
| 20619–20627 | 9 | — | &mut self | 1 | 1 | `end_right_pane_resize` | — |
| 20629–20639 | 11 | — | &self | 0 | 0 | `editor_scrollbar_row_height` | The row height the editor's scrollbar geometry is expressed in. |
| 20641–20653 | 13 | — | &self | 0 | 0 | `editor_block_line_height` | One source line of `block_index` as that block **really paints it**, in pixels. |
| 20655–20666 | 12 | — | &self | 0 | 1 | `editor_block_line_metric` | The line height the scrollbar's two directions must agree on for `block_index`: the block's |
| 20668–20677 | 10 | — | &self | 0 | 1 | `editor_scroll_owned_by_hand` | Whether a hand is dragging the editor's scroll right now — the editor's own thumb, or the |
| 20679–20686 | 8 | — | &self | 1 | 2 | `editor_position_authority` | Which source should name the editor viewport's top in this frame's scrollbar geometry. |
| 20688–20750 | 63 | — | &self | 3 | 4 | `editor_scrollbar_units` | — |
| 20752–20831 | 80 | — | &self | 8 | 3 | `editor_scrollbar_observed_units` | — |
| 20833–20915 | 83 | — | &self | 3 | 3 | `editor_scrollbar_target_offset` | — |
| 20917–21062 | 146 | — | &self | 14 | 4 | `scrollbar_metrics` | Returns `(origin_y, viewport_height, visible_fraction, progress)`. |
| 21064–21086 | 23 | — | &mut self | 0 | 1 | `begin_scrollbar_drag` | — |
| 21088–21118 | 31 | — | &mut self | 1 | 2 | `jump_scrollbar_from_pointer` | A press on the empty scrollbar track goes to the clicked position, animated through the |
| 21120–21149 | 30 | — | &mut self | 4 | 2 | `arm_scrollbar_drag` | Record that the pointer now owns the thumb, and tell the surface it is being dragged. |
| 21151–21225 | 75 | — | &mut self | 7 | 3 | `apply_scrollbar_progress` | Move the surface `kind` scrolls to `target_progress` (0.0 is the top, 1.0 the bottom). |
| 21227–21284 | 58 | — | &mut self | 3 | 6 | `animate_editor_scroll_to_progress` | 1 await · Travel the editor to `target_progress` through the editor's own scroll tween. |
| 21286–21315 | 30 | — | &mut self | 2 | 1 | `update_scrollbar_drag` | — |
| 21317–21328 | 12 | — | &mut self | 4 | 1 | `end_scrollbar_drag` | — |
| 21330–21402 | 73 | — | &self | 4 | 4 | `render_scrollbar` | — |
| 21403–21430 | 28 | — | &mut self | 1 | 1 | `on_quick_open` | — |
| 21431–21454 | 24 | — | &mut self | 1 | 1 | `activate_global_search` | — |
| 21456–21458 | 3 | — | &mut self | 0 | 0 | `on_search_all` | — |
| 21459–21499 | 41 | — | &mut self | 3 | 4 | `spawn_external_export_target` | — |
| 21501–21504 | 4 | — | &mut self | 0 | 0 | `spawn_external_export` | — |
| 21506–21558 | 53 | — | &mut self | 6 | 8 | `on_save_note` | 1 await |
| 21560–21567 | 8 | — | &mut self | 1 | 2 | `on_undo` | — |
| 21568–21575 | 8 | — | &mut self | 1 | 2 | `on_redo` | — |
| 21577–21585 | 9 | — | &self | 0 | 0 | `formatting_targets_editor` | — |
| 21587–21610 | 24 | — | &self | 1 | 2 | `markdown_formatting_document` | The document a Markdown formatting command may edit, if there is one. |
| 21612–21634 | 23 | — | &mut self | 2 | 3 | `apply_markdown_wrap` | — |
| 21636–21661 | 26 | — | &mut self | 2 | 3 | `apply_markdown_separator` | `Cmd+Alt+H`: insert a thematic break as its own paragraph, with a blank line above and |
| 21663–21685 | 23 | — | &mut self | 2 | 3 | `apply_markdown_heading` | — |
| 21687–21714 | 28 | — | &mut self | 2 | 3 | `apply_markdown_code_block` | `Cmd+§`: fence the selection, or the current line when nothing is selected. |
| 21716–21718 | 3 | — | &mut self | 0 | 0 | `on_toggle_bold` | — |
| 21720–21722 | 3 | — | &mut self | 0 | 0 | `on_toggle_italic` | — |
| 21724–21731 | 8 | — | &mut self | 0 | 0 | `on_toggle_strikethrough` | — |
| 21733–21740 | 8 | — | &mut self | 0 | 0 | `on_toggle_inline_code` | — |
| 21742–21749 | 8 | — | &mut self | 0 | 0 | `on_toggle_code_block` | — |
| 21751–21753 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_1` | — |
| 21755–21757 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_2` | — |
| 21759–21761 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_3` | — |
| 21763–21765 | 3 | — | &mut self | 0 | 0 | `on_insert_separator` | — |
| 21766–21783 | 18 | — | &mut self | 1 | 1 | `copy_editor_selection` | — |
| 21785–21813 | 29 | — | &mut self | 2 | 1 | `cut_editor_selection` | — |
| 21815–21824 | 10 | — | &self | 1 | 1 | `vault_switcher_selected_text` | — |
| 21826–21832 | 7 | — | &self | 0 | 1 | `copy_vault_switcher_selection` | — |
| 21834–21844 | 11 | — | &mut self | 0 | 1 | `cut_vault_switcher_selection` | — |
| 21846–21854 | 9 | — | &mut self | 1 | 1 | `paste_vault_switcher_clipboard` | — |
| 21856–21862 | 7 | — | &mut self | 0 | 0 | `select_all_vault_switcher` | — |
| 21864–21872 | 9 | — | &self | 1 | 1 | `search_input_selected_text` | — |
| 21874–21880 | 7 | — | &self | 0 | 1 | `copy_search_input_selection` | — |
| 21882–21888 | 7 | — | &mut self | 0 | 1 | `cut_search_input_selection` | — |
| 21890–21896 | 7 | — | &mut self | 0 | 1 | `paste_search_input_clipboard` | — |
| 21898–21904 | 7 | — | &mut self | 0 | 0 | `select_all_search_input` | — |
| 21906–21916 | 11 | — | &mut self | 0 | 0 | `paste_editor_clipboard` | Standard paste: insert the clipboard's rich flavour as Markdown where the platform can read |
| 21918–21921 | 4 | — | &mut self | 0 | 0 | `paste_editor_clipboard_literal` | `Shift+Cmd+V`: the escape hatch that skips conversion entirely. |
| 21923–21957 | 35 | — | &mut self | 3 | 2 | `paste_editor_clipboard_inner` | — |
| 21959–21974 | 16 | — | &mut self | 1 | 1 | `select_all_editor` | — |
| 21976–21993 | 18 | — | &mut self | 6 | 6 | `on_copy` | — |
| 21994–22011 | 18 | — | &mut self | 6 | 6 | `on_cut` | — |
| 22012–22029 | 18 | — | &mut self | 6 | 6 | `on_paste` | — |
| 22030–22050 | 21 | — | &mut self | 6 | 6 | `on_paste_plain_text` | `Shift+Cmd+V`. Every input surface pastes literally here: the escape hatch is about the |
| 22051–22070 | 20 | — | &mut self | 6 | 6 | `on_select_all` | — |
| 22071–22121 | 51 | — | &mut self | 7 | 5 | `edit_history` | — |
| 22122–22139 | 18 | — | &mut self | 1 | 1 | `request_close_other_tabs` | Close the tabs "Close Others" would close, keeping `anchor`. |
| 22141–22151 | 11 | — | &mut self | 0 | 1 | `request_close_tabs_to_the_right` | Close the tabs "Close to the Right" would close, starting after `anchor`. |
| 22153–22191 | 39 | — | &mut self | 5 | 3 | `request_close_tabs` | Run a bulk close through [`Self::request_close_tab`] once per candidate. |
| 22193–22209 | 17 | — | &mut self | 2 | 2 | `toggle_tab_lock` | Flip one tab's lock and persist the strip. |
| 22211–22231 | 21 | — | &mut self | 3 | 1 | `set_tab_color` | Set or clear one tab's colour label and persist the strip. |
| 22233–22251 | 19 | — | &mut self | 2 | 2 | `move_tab_by` | Move one tab one slot left (`delta < 0`) or right. |
| 22253–22302 | 50 | — | &mut self | 7 | 5 | `request_close_tab` | — |
| 22304–22325 | 22 | — | &mut self | 2 | 4 | `close_pending_tabs_for_document` | — |
| 22327–22332 | 6 | — | &mut self | 0 | 1 | `on_close_tab` | — |
| 22334–22336 | 3 | — | &mut self | 0 | 0 | `on_next_tab` | — |
| 22338–22340 | 3 | — | &mut self | 0 | 0 | `on_previous_tab` | — |
| 22342–22356 | 15 | — | &mut self | 1 | 1 | `cycle_tab` | Focus the neighbouring tab in the strip. |
| 22358–22362 | 5 | — | &mut self | 0 | 0 | `on_new_note` | — |
| 22363–22367 | 5 | — | &mut self | 0 | 0 | `on_new_folder` | — |
| 22368–22372 | 5 | — | &self | 0 | 0 | `spawn_create` | — |
| 22374–22382 | 9 | — | &self | 1 | 1 | `context_create_parent` | — |
| 22384–22461 | 78 | — | &self | 9 | 7 | `spawn_create_with_parent` | — |
| 22463–22491 | 29 | — | &mut self | 5 | 3 | `keep_mine` | — |
| 22493–22495 | 3 | — | &mut self | 0 | 0 | `on_keep_mine` | — |
| 22497–22520 | 24 | — | &mut self | 2 | 3 | `reload_disk` | — |
| 22522–22524 | 3 | — | &mut self | 0 | 0 | `on_reload_disk` | — |
| 22526–22558 | 33 | — | &mut self | 3 | 6 | `save_copy` | 1 await |
| 22560–22562 | 3 | — | &mut self | 0 | 0 | `on_save_copy` | — |
| 22564–22592 | 29 | — | &mut self | 5 | 2 | `close_tab` | — |
| 22594–22602 | 9 | — | &mut self | 1 | 1 | `prune_unreferenced_clean_documents` | — |
| 22604–22625 | 22 | — | &mut self | 0 | 3 | `sync_session_model` | — |
| 22627–22634 | 8 | — | &mut self | 2 | 1 | `schedule_session_write` | — |
| 22636–22644 | 9 | — | &mut self | 0 | 0 | `mark_session_dirty` | — |
| 22646–22705 | 60 | — | &mut self | 10 | 5 | `maybe_persist_session` | — |
| 22707–22716 | 10 | — | &mut self | 2 | 1 | `schedule_decorations_write` | — |
| 22718–22720 | 3 | — | &mut self | 0 | 0 | `mark_decorations_dirty` | — |
| 22722–22780 | 59 | — | &mut self | 10 | 5 | `maybe_persist_decorations` | — |
| 22782–22795 | 14 | — | &mut self | 1 | 1 | `set_tree_label` | — |
| 22797–22830 | 34 | — | &mut self | 2 | 1 | `sync_tree_list_rows` | — |
| 22832–22864 | 33 | — | &mut self | 2 | 1 | `sync_flat_list_rows` | — |
| 22866–22891 | 26 | — | &mut self | 3 | 3 | `expand_tree_ancestors_for_file` | — |
| 22893–22913 | 21 | — | &mut self | 2 | 1 | `request_sidebar_reveal_for_active_file` | — |
| 22915–22942 | 28 | — | &mut self | 1 | 1 | `disable_sidebar_follow_for_manual_scroll` | A wheel or a scrollbar drag over the file list is the reader taking the scroll back. |
| 22944–22959 | 16 | — | &mut self | 1 | 1 | `apply_deferred_session_dirty` | Perform a session capture+persist a scroll handler queued instead of performing. |
| 22961–23009 | 49 | — | &mut self | 2 | 5 | `install_sidebar_scroll_handlers` | Watch the two file lists for a scroll the reader performed. |
| 23011–23032 | 22 | — | &mut self | 3 | 3 | `toggle_sidebar_follow_active` | — |
| 23034–23054 | 21 | — | &mut self | 3 | 3 | `reveal_pending_tree_file` | — |
| 23056–23072 | 17 | — | &mut self | 3 | 3 | `reveal_pending_flat_file` | — |
| 23074–23087 | 14 | — | &self | 1 | 2 | `flat_row_height` | The painted height of one flat-list row in the mode the settings currently select. |
| 23089–23178 | 90 | — | &mut self | 9 | 5 | `request_flat_previews` | 1 await · Keep the two-line flat list's preview cache warm for the rows on and near the screen. |
| 23180–23192 | 13 | — | &mut self | 1 | 2 | `restore_pending_tree_scroll` | — |
| 23194–23206 | 13 | — | &mut self | 1 | 2 | `restore_pending_flat_scroll` | — |
| 23208–23253 | 46 | — | &mut self | 5 | 3 | `capture_sidebar_view_state_model` | — |
| 23255–23267 | 13 | — | &mut self | 2 | 2 | `capture_sidebar_view_state_if_changed` | — |
| 23269–23276 | 8 | — | &self | 0 | 2 | `document_id_for_relative_path` | — |
| 23278–23292 | 15 | — | &self | 2 | 3 | `spawn_external_reconcile` | — |
| 23294–23330 | 37 | — | &mut self | 2 | 3 | `detach_removed_external_document` | — |
| 23332–23371 | 40 | — | &mut self | 4 | 3 | `remove_external_entry_now` | — |
| 23373–23394 | 22 | — | &mut self | 1 | 2 | `request_remove_external_entry` | — |
| 23396–23405 | 10 | — | &mut self | 1 | 2 | `cancel_external_close_prompt` | — |
| 23407–23429 | 23 | — | &mut self | 3 | 2 | `discard_external_close_prompt` | — |
| 23431–23447 | 17 | — | &self | 3 | 2 | `managed_mirror_forced_base` | — |
| 23449–23452 | 4 | — | &mut self | 0 | 0 | `queue_managed_mirror_flush` | — |
| 23454–23464 | 11 | — | &mut self | 1 | 1 | `begin_external_remove_export` | — |
| 23466–23560 | 95 | — | &mut self | 13 | 6 | `confirm_external_close_save` | 1 await |
| 23562–24084 | 523 | — | &mut self | 28 | 11 | `render_tree` | — |
| 24086–24580 | 495 | — | &mut self | 18 | 10 | `render_flat_files` | — |
| 24582–24831 | 250 | — | &mut self | 10 | 8 | `render_git_changes_sidebar` | — |
| 24833–24895 | 63 | — | &self | 6 | 3 | `render_git_sidebar_callout` | — |
| 24897–24906 | 10 | — | &self | 0 | 2 | `ordered_activity_rail_system_keys` | — |
| 24908–24934 | 27 | — | &self | 0 | 2 | `ordered_activity_rail_plugin_commands` | — |
| 24936–24940 | 5 | — | &self | 0 | 2 | `activity_rail_insertion_line_for` | — |
| 24942–24948 | 7 | — | &mut self | 0 | 0 | `begin_activity_rail_drag` | — |
| 24950–24966 | 17 | — | &mut self | 3 | 1 | `update_activity_rail_drag` | — |
| 24968–24994 | 27 | — | &mut self | 3 | 1 | `finish_activity_rail_gesture` | Finish a rail pointer gesture over `target`. Returns true only for an ordinary click on |
| 24996–25022 | 27 | — | &mut self | 6 | 2 | `reorder_activity_rail_item` | — |
| 25024–25038 | 15 | — | &self | 0 | 0 | `render_sidebar_filter` | The sidebar: the panel only. |
| 25040–25227 | 188 | — | &self | 5 | 5 | `render_filter_field` | One filter field, as a row `row_height` tall. |
| 25229–25394 | 166 | — | &mut self | 9 | 8 | `render_sidebar` | — |
| 25396–25488 | 93 | — | &mut self | 2 | 3 | `render_right_pane` | The right pane: header, mode body, mode switcher, and the resize band on its left edge. |
| 25490–25511 | 22 | — | &self | 1 | 1 | `render_right_pane_header` | The strip at the top of the pane. |
| 25513–25527 | 15 | — | &mut self | 2 | 2 | `render_right_pane_body` | Turn the selected mode into the content the pane frames. |
| 25529–25533 | 5 | — | &mut self | 1 | 1 | `right_pane_content` | — |
| 25535–25581 | 47 | — | &mut self | 1 | 3 | `right_pane_outline` | The outline of the active note, or the reason there is none. |
| 25583–25600 | 18 | — | &self | 0 | 0 | `centre_outline_row` | Put outline row `active` in the middle of the pane. |
| 25602–25718 | 117 | — | &mut self | 5 | 6 | `render_outline_pane` | — |
| 25720–25763 | 44 | — | &mut self | 2 | 1 | `sync_outline_list_rows` | Splice the outline list to the headings currently in the note. |
| 25765–25802 | 38 | — | &mut self | 1 | 1 | `activate_outline_heading` | Jump the editor to a heading. |
| 25804–25824 | 21 | — | &self | 1 | 1 | `render_right_pane_switcher` | The mode switcher at the bottom of the pane. |
| 25826–25854 | 29 | — | &self | 1 | 3 | `right_pane_mode_button` | — |
| 25856–25895 | 40 | — | &self | 2 | 3 | `status_right_pane_toggle` | The topbar toggle, placed to the right of the editor-fullscreen control. |
| 25897–25925 | 29 | — | &self | 2 | 3 | `sidebar_follow_button` | — |
| 25927–25956 | 30 | — | &self | 1 | 3 | `tree_sort_button` | — |
| 25958–26020 | 63 | — | &self | 3 | 5 | `collapse_tree_button` | The sidebar's expand/collapse-all control. |
| 26022–26044 | 23 | — | &self | 0 | 3 | `sidebar_settings_button` | The settings entry point that used to live in the sidebar footer. |
| 26046–26065 | 20 | — | &self | 0 | 1 | `rail_search_button` | The search mode's rail entry. |
| 26067–26081 | 15 | — | &self | 0 | 1 | `rail_read_aloud_button` | — |
| 26083–26432 | 350 | — | &self | 12 | 3 | `render_read_aloud_sidebar` | — |
| 26434–26455 | 22 | — | &self | 0 | 1 | `rail_open_vault_button` | The file-tree mode's rail entry. |
| 26457–26472 | 16 | — | &self | 0 | 1 | `rail_flat_files_button` | — |
| 26474–26489 | 16 | — | &self | 0 | 1 | `rail_git_changes_button` | — |
| 26491–26542 | 52 | — | &self | 1 | 4 | `rail_plugin_button` | A plugin command's rail entry. |
| 26544–26590 | 47 | — | &self | 3 | 3 | `rail_plugin_overflow_button` | The rail's overflow control: the arrow that opens the popup holding the plugin modes that |
| 26592–26664 | 73 | — | &self | 4 | 2 | `render_activity_rail_plugin_overflow` | The popup behind the rail's overflow arrow. |
| 26666–26694 | 29 | — | &self | 0 | 3 | `new_note_button` | — |
| 26696–26724 | 29 | — | &self | 0 | 3 | `new_folder_button` | — |
| 26726–26785 | 60 | — | &self | 0 | 3 | `top_vault_selector` | The vault selector, at the left end of the top command bar. |
| 26787–26823 | 37 | — | &self | 2 | 3 | `status_sidebar_toggle` | The sidebar toggle, at the left end of the bottom bar. |
| 26825–26910 | 86 | — | &self | 7 | 4 | `render_search_correction_strip` | — |
| 26912–26948 | 37 | — | &self | 3 | 1 | `render_search_stats_strip` | — |
| 26950–27000 | 51 | — | &mut self | 3 | 2 | `prepare_search_result_rows` | Rebuild the prepared sidebar search rows when any of their inputs changed. |
| 27002–27029 | 28 | — | &mut self | 3 | 1 | `reveal_search_results_page_when_visible` | Reveal the next page of content hits when the last loaded row is already on screen. |
| 27031–27046 | 16 | — | &mut self | 2 | 2 | `sync_search_results_list` | Keep the virtual list's item count in step with the prepared rows. |
| 27048–27065 | 18 | — | &mut self | 2 | 1 | `reveal_selected_search_result` | Scroll the selected row into view. |
| 27067–27086 | 20 | — | &mut self | 2 | 1 | `activate_search_result_row` | Open the prepared sidebar search row the user activated. |
| 27088–27524 | 437 | — | &mut self | 11 | 8 | `render_global_search` | — |
| 27526–27684 | 159 | — | &mut self | 10 | 8 | `render_document_breadcrumbs` | The breadcrumb row. `Stateful` because the row owns the read-only double click: `.id()` is what |
| 27686–27797 | 112 | — | &mut self | 1 | 3 | `render_topbar` | — |
| 27799–28023 | 225 | — | &mut self | 10 | 10 | `render_tabbar` | The tab strip, which belongs to the editor column. |
| 28025–28053 | 29 | — | &self | 1 | 4 | `render_document_more_control` | — |
| 28055–28120 | 66 | — | &self | 4 | 3 | `render_git_navigation_controls` | — |
| 28122–28135 | 14 | — | &self | 0 | 4 | `active_git_file_changed` | — |
| 28137–28141 | 5 | — | &self | 0 | 0 | `editor_focus_mode_active` | — |
| 28143–28168 | 26 | — | &mut self | 1 | 1 | `sync_editor_focus_mode_panels` | Keep the transient panel composition coherent with the editor's fullscreen mode. |
| 28170–28208 | 39 | — | &mut self | 4 | 2 | `toggle_editor_focus_mode` | — |
| 28210–28229 | 20 | — | &self | 0 | 0 | `render_editor_page_controls` | The editor's page navigation: one chevron up, one chevron down. |
| 28231–28279 | 49 | — | &self | 5 | 8 | `page_control` | One half of the page pair. |
| 28281–28304 | 24 | — | &self | 1 | 3 | `render_editor_focus_control` | — |
| 28306–28653 | 348 | — | &mut self | 16 | 9 | `render_git_history_popup` | — |
| 28655–28683 | 29 | — | &self | 2 | 3 | `history_button` | — |
| 28685–28801 | 117 | — | &mut self | 15 | 8 | `sync_editor_list` | — |
| 28803–28871 | 69 | — | &mut self | 6 | 6 | `scroll_editor_to_top` | 1 await |
| 28873–28893 | 21 | — | &mut self | 2 | 1 | `finish_scroll_editor_to_top` | — |
| 28895–28924 | 30 | — | &mut self | 1 | 1 | `scroll_editor_to_bottom` | Jump the editor to the very bottom of the document — the `Shift` half of the page-down control. |
| 28926–29094 | 169 | — | &mut self | 16 | 6 | `prepare_editor_surface` | — |
| 29096–29178 | 83 | — | &mut self | 7 | 3 | `render_editor` | — |
| 29180–29194 | 15 | — | &mut self | 1 | 1 | `focus_find_field` | Move input focus to one of the find bar's fields, opening the replace row when the |
| 29196–29202 | 7 | — | &self | 2 | 1 | `find_field_text` | The text of one find field, without moving focus. |
| 29204–29238 | 35 | — | &self | 2 | 2 | `find_input_byte_for_point` | The byte offset in one find field that lies under `point`. |
| 29240–29269 | 30 | — | &mut self | 3 | 5 | `begin_find_field_pointer` | Press inside one find field: focus it, then place the caret, extend the existing selection |
| 29271–29295 | 25 | — | &mut self | 2 | 1 | `update_find_field_drag` | Extend a find-field selection while the left button is held, which is what makes the |
| 29297–29424 | 128 | — | &self | 8 | 2 | `render_find_field` | One of the find bar's two single-line fields. |
| 29426–29897 | 472 | — | &mut self | 19 | 4 | `render_find_in_file` | The in-note find bar. |
| 29899–29956 | 58 | — | &mut self | 0 | 1 | `render_conflict_banner` | — |
| 29958–30599 | 642 | — | &self | 23 | 6 | `render_read_aloud_launch_panel` | — |
| 30601–30699 | 99 | — | &self | 2 | 2 | `render_tts_consent_overlay` | — |
| 30701–30790 | 90 | — | &self | 0 | 3 | `render_read_aloud_document_change_prompt` | — |
| 30792–30806 | 15 | — | &self | 1 | 2 | `status_bar_inset` | The bottom inset a floating surface needs so it clears the bottom bar. |
| 30808–30867 | 60 | — | &self | 2 | 4 | `status_read_aloud_button` | The speaker the bottom bar shows while Read Aloud has a live player. |
| 30869–31001 | 133 | — | &mut self | 1 | 4 | `render_status` | The bottom bar: the sidebar toggle and the mode rail on the left, the file readouts and the |
| 31003–31047 | 45 | — | &self | 10 | 2 | `render_activity_rail` | The horizontal mode rail that sits at the left end of the bottom bar. |
| 31049–31102 | 54 | — | &self | 3 | 4 | `rail_button` | One control in the horizontal mode rail. |
| 31104–31177 | 74 | — | &self | 1 | 2 | `render_spotlight_row` | A palette row whose title is a file name, a folder name or a command title. |
| 31179–31274 | 96 | — | &self | 1 | 2 | `render_spotlight_content_row` | — |
| 31276–31284 | 9 | — | &self | 0 | 0 | `render_spotlight_section_header` | — |
| 31286–31768 | 483 | — | &mut self | 41 | 7 | `render_spotlight` | — |
| 31770–31852 | 83 | — | &self | 3 | 2 | `render_vault_switcher_search_field` | The vault switcher's name filter, rendered as the popup's header row. |
| 31854–32040 | 187 | — | &mut self | 12 | 5 | `render_vault_switcher` | — |
| 32042–32049 | 8 | — | &self | 4 | 1 | `font_family_for_target` | — |
| 32051–32069 | 19 | — | &mut self | 4 | 2 | `adjust_font_size` | — |
| 32071–32086 | 16 | — | &mut self | 4 | 1 | `set_font_family` | — |
| 32088–32098 | 11 | — | &mut self | 1 | 2 | `apply_editor_font_preset` | — |
| 32100–32140 | 41 | — | &self | 0 | 2 | `settings_font_button` | — |
| 32142–32282 | 141 | — | &mut self | 3 | 6 | `render_font_picker` | — |
| 32284–32308 | 25 | — | — | 0 | 1 | `settings_button` | — |
| 32310–32338 | 29 | — | &self | 2 | 2 | `settings_nav_item` | — |
| 32340–32372 | 33 | — | — | 0 | 0 | `settings_row` | — |
| 32374–33105 | 732 | — | &mut self | 17 | 5 | `render_settings_content` | — |
| 33107–33331 | 225 | — | &mut self | 1 | 3 | `render_plugin_command_picker` | — |
| 33333–33613 | 281 | — | &mut self | 3 | 4 | `render_transform_preview` | — |
| 33615–33756 | 142 | — | &mut self | 1 | 1 | `render_settings_overlay` | — |
| 33758–33825 | 68 | — | &mut self | 4 | 3 | `render_spell_suggestion_menu` | — |
| 33827–34496 | 670 | — | &mut self | 35 | 8 | `render_context_menu` | — |
| 34498–34644 | 147 | — | &self | 3 | 4 | `render_external_close_prompt` | — |
| 34646–34793 | 148 | — | &self | 3 | 3 | `render_git_rename_prompt` | — |
| 34795–34814 | 20 | — | &self | 0 | 1 | `render_notice` | — |

<a id="f0-at-34817"></a>

#### `impl Drop for WorkspaceWindow` — lines 34817–34846 · 30 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 34818–34845 | 28 | — | &mut self | 4 | 1 | `drop` | — |

<a id="f0-at-34848"></a>

#### `impl EntityInputHandler for WorkspaceWindow` — lines 34848–35363 · 516 lines · 8 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 34849–34899 | 51 | — | &mut self | 5 | 2 | `text_for_range` | — |
| 34901–34966 | 66 | — | &mut self | 6 | 2 | `selected_text_range` | — |
| 34968–35005 | 38 | — | &self | 5 | 2 | `marked_text_range` | — |
| 35007–35030 | 24 | — | &mut self | 4 | 1 | `unmark_text` | — |
| 35032–35103 | 72 | — | &mut self | 11 | 4 | `replace_text_in_range` | — |
| 35105–35199 | 95 | — | &mut self | 12 | 3 | `replace_and_mark_text_in_range` | — |
| 35201–35297 | 97 | — | &mut self | 3 | 4 | `bounds_for_range` | — |
| 35299–35362 | 64 | — | &mut self | 5 | 3 | `character_index_for_point` | — |

<a id="f0-at-35365"></a>

#### `impl Focusable for WorkspaceWindow` — lines 35365–35369 · 5 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 35366–35368 | 3 | — | &self | 0 | 0 | `focus_handle` | — |

<a id="f0-at-35766"></a>

#### `impl Render for EditorSurface` — lines 35766–36531 · 766 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 35767–36530 | 764 | — | &mut self | 31 | 7 | `render` | — |

<a id="f0-at-36533"></a>

#### `impl Render for WorkspaceWindow` — lines 36533–36772 · 240 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 36534–36771 | 238 | — | &mut self | 5 | 3 | `render` | — |

<a id="f0-at-39615"></a>

#### `impl PageSim` — lines 39615–39674 · 60 lines · 5 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 39616–39618 | 3 | — | &self | 0 | 0 | `top_of` | — |
| 39620–39624 | 5 | — | &self | 0 | 0 | `content` | The absolute content offset a `ListOffset` names — the only quantity that can be compared |
| 39626–39645 | 20 | — | &self | 2 | 2 | `offset_at` | The inverse of [`Self::content`]: the `ListOffset` that puts content offset `content` at |
| 39647–39658 | 12 | — | &self | 1 | 1 | `rows` | — |
| 39660–39673 | 14 | — | &self | 0 | 0 | `page_down` | One page down, through the real functions, with `snapshot` the frame they are given. |

<a id="f0-traits"></a>

### Traits

_No trait definitions._

<a id="f0-fns"></a>

### Free functions

242 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 304–359 | 56 | — | 1 | 3 | `windows_caption_cluster` | The caption cluster for `window`: an empty drag strip, then minimize, maximize/restore, close. |
| 361–389 | 29 | — | 1 | 4 | `caption_button` | cfg(target_os = "windows") · One caption button. |
| 391–406 | 16 | — | 0 | 2 | `floating_windows_caption` | cfg(target_os = "windows") · The caption for a window with no topbar of its own, pinned to its top-right corner. |
| 408–414 | 7 | — | 0 | 0 | `floating_windows_caption` | cfg(not(target_os = "windows")) · macOS counterpart of [`floating_windows_caption`]: nothing, because the traffic lights are already |
| 473–490 | 18 | — | 1 | 1 | `split_activity_rail_plugins` | Split the plugin mode entries into the ones the rail shows inline and the ones behind the |
| 492–506 | 15 | — | 0 | 0 | `rail_section_divider` | The vertical rule that separates one run of rail controls from the next. |
| 755–761 | 7 | — | 2 | 1 | `find_field_slot` | Which slot of `find_input_bounds` a find field's hit-test bounds live in. |
| 763–779 | 17 | — | 0 | 0 | `editor_scroll_eased` | How far along its travel an editor scroll tween is at `step` of `frames`, in `0.0..=1.0`. |
| 781–793 | 13 | — | 1 | 2 | `editor_scroll_tween_line` | The source line an editor scroll tween should be showing at `step` of `frames`. |
| 795–813 | 19 | — | 0 | 0 | `editor_page_target_y` | The y a page turn puts at the top of the viewport: one viewport on, less the overlap. |
| 815–896 | 82 | — | 4 | 2 | `editor_page_offset_for_y` | The list offset that puts `target_y` at the top of the viewport. |
| 934–946 | 13 | — | 0 | 0 | `editor_page_down_path` | The line a page down travels: from the reader to one page *below* them. |
| 948–962 | 15 | — | 0 | 0 | `editor_page_up_path` | The line a page up travels: from one page *above* the remembered destination down onto it. |
| 964–970 | 7 | — | 0 | 0 | `editor_list_offsets_match` | Whether two list offsets name the same position, to within the sub-pixel slack a layout round |
| 980–995 | 16 | — | 0 | 2 | `loading_spinner_glyph` | The busy glyph to draw right now. |
| 997–1003 | 7 | — | 0 | 0 | `search_result_tooltip_key` | The tooltip key for the search result at `index`. |
| 1005–1025 | 21 | — | 0 | 2 | `spotlight_title_text` | A palette row's title with the query's own terms picked out. |
| 1027–1035 | 9 | — | 0 | 0 | `spotlight_highlight_terms` | The terms a palette row should be highlighted against. |
| 1037–1039 | 3 | — | 0 | 0 | `activity_rail_plugin_key` | — |
| 1041–1054 | 14 | — | 4 | 2 | `ordered_visible_activity_rail_keys` | — |
| 1056–1103 | 48 | — | 6 | 2 | `reordered_activity_rail_preference` | — |
| 1105–1107 | 3 | — | 0 | 0 | `minimap_wheel_scroll_distance` | — |
| 1119–1129 | 11 | — | 7 | 1 | `tree_label_color` | — |
| 1141–1167 | 27 | — | 2 | 2 | `tab_ground` | The ground of one tab: the theme's own active or inactive surface, tinted by the tab's colour |
| 1169–1180 | 12 | — | 7 | 1 | `tab_label_color_name` | The name a notice gives one label colour, so the confirmation says which swatch landed. |
| 1182–1216 | 35 | — | 2 | 2 | `selection_highlight_halves` | Where a single-line field's selection highlight falls when its text is split at the caret. |
| 1218–1224 | 7 | — | 0 | 2 | `unix_now_ms` | — |
| 1226–1233 | 8 | — | 4 | 1 | `git_auto_commit_interval_label` | — |
| 1235–1244 | 10 | — | 6 | 1 | `next_git_auto_commit_interval` | — |
| 1246–1272 | 27 | — | 4 | 1 | `breadcrumb_parts` | — |
| 1274–1285 | 12 | — | 1 | 1 | `middle_ellipsis` | — |
| 1287–1306 | 20 | — | 4 | 5 | `relative_modified_label` | — |
| 1308–1324 | 17 | — | 3 | 3 | `soft_wrap_filename` | — |
| 1326–1340 | 15 | — | 0 | 1 | `utc_timestamp_label` | — |
| 1344–1355 | 12 | — | 3 | 2 | `civil_from_days` | — |
| 1357–1366 | 10 | — | 1 | 2 | `effective_external_status` | — |
| 1368–1381 | 14 | — | 2 | 1 | `external_entry_needs_save_as` | Whether "Save" has to ask for a path before it can write the mirror out. |
| 1383–1405 | 23 | — | 4 | 1 | `external_status_color` | The colour that marks a mirror's status. |
| 1407–1413 | 7 | — | 0 | 0 | `external_status_has_dot` | Whether a mirror's status earns a dot, or only the remove control. |
| 1415–1482 | 68 | — | 1 | 4 | `external_status_control` | The mirror status control: a status dot that becomes the remove cross under the pointer. |
| 1484–1507 | 24 | — | 2 | 2 | `flat_node_display_name` | The name a flat file row shows and is matched on. |
| 1523–1547 | 25 | — | 2 | 2 | `flat_row_preview` | The single-line text preview a two-line flat row shows for a note body. |
| 1549–1564 | 16 | — | 0 | 0 | `flat_preview_window` | The row indices whose previews the two-line flat list keeps warm. |
| 1566–1606 | 41 | — | 6 | 4 | `rebase_source_ranges_after_edit` | — |
| 1615–1620 | 6 | — | 1 | 1 | `normalize_editor_paste_text` | — |
| 1622–1645 | 24 | — | 1 | 1 | `shaped_single_line_width` | — |
| 1647–1679 | 33 | — | 0 | 2 | `filter_match_highlights` | The match highlight for a filtered row's label. |
| 1681–1726 | 46 | — | 7 | 4 | `trailing_ellipsis_to_width` | UTF-8-safe trailing ellipsis for the GPUI 0.2.2 text-overflow workaround above. The caller |
| 1728–1849 | 122 | — | 5 | 3 | `excerpt_around_ranges_to_width` | A single-line excerpt of `value` that still contains `focus`, clipped to `max_width_px`. |
| 1752–1772 | 21 | — | 0 | 2 | `head_cut` | nested · Head-anchored cut with every range rebased onto the shorter text. |
| 1851–1888 | 38 | — | 3 | 2 | `match_centred_char_window` | Which char range of a value a match-centred excerpt should cover. |
| 2800–2853 | 54 | — | 3 | 2 | `validate_tts_manifest_exports` | — |
| 5174–5188 | 15 | — | 0 | 1 | `plugin_manifest_color` | — |
| 5329–5339 | 11 | — | 0 | 1 | `wrapped_row_index` | The index of the **visual row** that `byte` starts, from the byte each wrap boundary opens. |
| 5341–5386 | 46 | — | 4 | 3 | `match_row_segments` | Split a byte range into one `(row, start, end)` triple per **visual row** it spans. |
| 5652–5662 | 11 | — | 0 | 1 | `editor_block_layout_for_line` | — |
| 6216–6231 | 16 | — | 0 | 0 | `tree_projection_cache_matches` | — |
| 35371–35399 | 29 | — | 0 | 3 | `editor_block_has_dynamic_decorations` | — |
| 35401–35415 | 15 | — | 0 | 1 | `editor_block_is_shaped_line_eligible` | — |
| 35417–35477 | 61 | — | 6 | 3 | `editor_shaped_text_runs` | — |
| 35479–35496 | 18 | — | 0 | 0 | `shape_editor_static_line` | — |
| 35498–35522 | 25 | — | 0 | 0 | `shape_editor_number` | — |
| 35524–35564 | 41 | — | 3 | 2 | `measure_table_text` | Shape `text` as a single unwrapped line and return its width in pixels. |
| 35566–35624 | 59 | — | 2 | 1 | `table_column_metrics_px` | Measure — or reuse — the min-content and max-content pixel width of every column of one table. |
| 35626–35658 | 33 | — | 1 | 4 | `table_cell_box_widths` | Split the width a table row has to fill into one border-box width per cell. |
| 35660–35680 | 21 | — | 0 | 2 | `editor_shaped_number_canvas` | — |
| 35682–35706 | 25 | — | 0 | 2 | `editor_shaped_line_canvas` | — |
| 35708–35764 | 57 | — | 0 | 4 | `render_editor_surface_scrollbar` | — |
| 36774–36785 | 12 | — | 1 | 1 | `compact_single_line_preview` | — |
| 36787–36823 | 37 | — | 3 | 2 | `find_regex_shaded_ranges` | The byte ranges of `text` that a regex reads as syntax rather than as text to search for. |
| 36825–36852 | 28 | — | 1 | 3 | `find_field_text_run` | One segment of a find field, with the pattern's syntax drawn a shade lighter than the rest. |
| 36854–36881 | 28 | — | 1 | 1 | `find_count_label` | How a replacement is reported on the bar's strip. |
| 36883–36906 | 24 | — | 1 | 3 | `replacement_summary` | — |
| 36908–36915 | 8 | — | 1 | 2 | `character_count` | `1 character` / `3 characters` -- a count a person would read out loud. |
| 36917–36944 | 28 | — | 4 | 2 | `inline_title_styled_text` | — |
| 36946–37230 | 285 | — | 13 | 9 | `render_inline_title_block` | — |
| 37232–38168 | 937 | — | 86 | 16 | `render_editor_block` | — |
| 38170–38181 | 12 | — | 0 | 2 | `editor_pointer_row_for_point` | — |
| 38183–38200 | 18 | — | 1 | 1 | `spelling_block_height` | The extra height the editor context menu needs for its spelling block. |
| 38202–38217 | 16 | — | 0 | 0 | `editor_offset_for_pointer` | The source offset under `point`, resolved from the rows painted during prepaint. |
| 38219–38240 | 22 | — | 1 | 1 | `source_offset_for_pointer_row` | The source offset under `point` inside one captured row, resolving a rendered table cell first. |
| 38242–38265 | 24 | — | 0 | 4 | `pointer_cell_for_point` | Which cell of a rendered Markdown table row answers for `point`. |
| 38267–38280 | 14 | — | 2 | 3 | `pointer_cell_horizontal_distance` | How far `point` is outside one cell, horizontally. Zero when the point is within the cell's |
| 38282–38303 | 22 | — | 1 | 3 | `editor_pointer_row_for_selection` | Resolve the row a drag-selection should extend to. |
| 38305–38316 | 12 | — | 2 | 3 | `pointer_row_vertical_distance` | — |
| 38318–38348 | 31 | — | 3 | 3 | `source_offset_for_pointer` | — |
| 38350–38430 | 81 | — | 4 | 5 | `find_match_outline_overlay` | The outline quads for the find matches that fall inside one shaped layout. |
| 38432–38444 | 13 | — | 0 | 3 | `clip_highlights` | — |
| 38446–38455 | 10 | — | 1 | 1 | `clamp_char_boundary` | — |
| 38457–38470 | 14 | — | 2 | 1 | `rename_cursor_for_position` | — |
| 38479–38487 | 9 | — | 2 | 3 | `rename_word_class` | — |
| 38489–38527 | 39 | — | 6 | 2 | `rename_word_range` | — |
| 38529–38543 | 15 | pub(crate) | 1 | 1 | `word_range_utf16` | The UTF-16 range of the word under `caret_utf16` in a one-line field's text. |
| 38545–38563 | 19 | — | 4 | 4 | `apply_rename_pointer_press` | — |
| 38565–38569 | 5 | — | 0 | 1 | `rename_selection_range` | — |
| 38571–38577 | 7 | — | 2 | 2 | `rename_prepare_selection` | — |
| 38579–38587 | 9 | — | 1 | 2 | `rename_finish_selection` | — |
| 38589–38595 | 7 | — | 1 | 3 | `rename_finish_pointer_selection` | — |
| 38597–38605 | 9 | — | 0 | 1 | `delete_rename_selection` | — |
| 38607–38617 | 11 | — | 1 | 2 | `replace_rename_selection` | — |
| 38619–38638 | 20 | — | 3 | 5 | `sanitize_save_suggestion` | — |
| 38640–38647 | 8 | — | 0 | 1 | `previous_char_boundary` | — |
| 38649–38655 | 7 | — | 0 | 1 | `next_char_boundary` | — |
| 38657–38681 | 25 | — | 3 | 3 | `caret_visibility_scroll_delta` | — |
| 38683–38704 | 22 | — | 2 | 2 | `editor_platform_replacement_range` | Resolve GPUI's platform replacement range without letting a collapsed native range discard an |
| 38706–38718 | 13 | — | 0 | 0 | `editor_body_layout_local_byte` | Convert a visible-text byte into the byte space of the shaped body layout. Markdown list/task |
| 38720–38745 | 26 | — | 6 | 2 | `code_block_rounding` | — |
| 38747–38772 | 26 | — | 4 | 2 | `code_block_copy_range` | — |
| 38774–38782 | 9 | — | 1 | 2 | `git_history_date_label` | — |
| 38784–38786 | 3 | — | 0 | 0 | `git_history_day_label` | — |
| 38788–38795 | 8 | — | 1 | 3 | `editor_selection_anchor_offset` | — |
| 38797–38806 | 10 | — | 0 | 2 | `editor_current_selection_range` | — |
| 38808–38831 | 24 | — | 3 | 2 | `editor_source_offset_from_utf16` | — |
| 38833–38840 | 8 | — | 0 | 0 | `editor_source_range_from_utf16` | — |
| 38842–38850 | 9 | — | 0 | 0 | `editor_utf16_range_from_source` | — |
| 38852–38871 | 20 | pub(crate) | 4 | 4 | `utf8_offset_for_utf16_in_str` | — |
| 38873–38882 | 10 | — | 0 | 0 | `ui_text_scale` | The factor by which interface text grows for a given interface font size. |
| 38884–38886 | 3 | — | 0 | 0 | `scaled_ui_text_px` | — |
| 38888–38891 | 4 | — | 0 | 0 | `ui_text_px` | — |
| 38893–38900 | 8 | — | 0 | 0 | `ui_px` | A length in the same unit as `ui_text_px`: `base` at the interface font size's own scale, times the |
| 38902–38931 | 30 | — | 3 | 3 | `editor_drag_autoscroll_step` | Signed pixels per drag-selection autoscroll tick for a pointer at `pointer_y`, or `None` while the |
| 38933–38953 | 21 | — | 0 | 1 | `read_aloud_highlight_for_revision` | Whether the Read Aloud highlight belongs to the document revision currently on screen. |
| 38993–39036 | 44 | — | 4 | 3 | `editor_scrollbar_frame_units` | Resolve one frame of editor scrollbar / minimap geometry. |
| 39038–39056 | 19 | — | 0 | 0 | `wrap_aware_visible_units` | How many **source lines** a viewport of `viewport_visual_rows` rows shows in a document that is |
| 39058–39064 | 7 | — | 1 | 1 | `scrollbar_progress_from_units` | — |
| 39066–39096 | 31 | — | 3 | 2 | `measured_block_line_height` | The mean painted height of the captured lines belonging to `block_index`, in pixels. |
| 39098–39105 | 8 | — | 0 | 0 | `stable_block_span` | How many source lines one visual block spans, never zero. |
| 39107–39128 | 22 | — | 0 | 0 | `stable_block_height` | The pixel height of one block in the editor's **stable** unit space, from the height of one of |
| 39130–39140 | 11 | — | 0 | 0 | `stable_fraction_within_block` | How far into a block a pixel offset reaches, as a fraction of the block's stable height. |
| 39142–39171 | 30 | — | 0 | 0 | `stable_offset_within_block` | The pixel offset inside a block that names `target_units`, in the same stable space. |
| 39173–39180 | 8 | — | 0 | 0 | `center_fixed_row_list_item` | — |
| 39182–39198 | 17 | — | 2 | 1 | `vertical_scrollbar_geometry` | — |
| 39200–39262 | 63 | — | 9 | 5 | `start_watcher_service` | — |
| 39264–39384 | 121 | — | 13 | 6 | `start_initial_index` | — |
| 39386–39409 | 24 | — | 0 | 1 | `index_document` | — |
| 39411–39424 | 14 | — | 1 | 1 | `selected_character_count` | — |
| 39426–39442 | 17 | — | 0 | 0 | `read_aloud_offset_in_chunk` | The source byte a spoken fraction of the chunk names. |
| 39444–39452 | 9 | — | 0 | 0 | `read_aloud_position` | The position inside the chunk being spoken, from the frozen part and the still-running part. |
| 39454–39472 | 19 | — | 2 | 3 | `focus_mode_panel_transition` | Pure form of the editor-fullscreen panel memory, so the transition table is testable without a |
| 39474–39476 | 3 | — | 0 | 0 | `path_is_within` | — |
| 39478–39480 | 3 | — | 0 | 0 | `normalize_rename_stem` | — |
| 39482–39489 | 8 | — | 0 | 0 | `rename_scroll_offset` | — |
| 39491–39505 | 15 | — | 0 | 1 | `rename_lane_width` | The width a rename lane actually painted, or `estimate` while no frame has measured it yet. |
| 39507–39521 | 15 | — | 1 | 2 | `rename_target_relative_path` | — |
| 39523–39535 | 13 | — | 0 | 1 | `watcher_echo_matches_known_rename` | — |
| 39537–39548 | 12 | — | 1 | 2 | `rewritten_relative_path` | — |
| 39550–39554 | 5 | — | 0 | 1 | `is_markdown_path` | — |
| 39560–39573 | 14 | — | 0 | 0 | `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` | test · The find counter reads as a sentence, and it never names a hit the match set does not have. |
| 39575–39599 | 25 | — | 1 | 1 | `a_page_step_is_one_viewport_less_the_overlap` | test · A page turn is one viewport less the overlap, and the overlap is the same distance on every |
| 39676–39685 | 10 | — | 0 | 1 | `page_sim` | — |
| 39687–39697 | 11 | — | 0 | 0 | `page_frame_lags` | How far behind the reader the frame a turn measures against can be, in pixels. |
| 39699–39753 | 55 | — | 4 | 3 | `five_pages_down_and_five_pages_back_return_to_the_origin` | test · Five page downs move the viewport by exactly five steps, and five page ups return to the |
| 39755–39783 | 29 | — | 2 | 3 | `every_page_keeps_the_same_overlap` | test · The overlap is a real distance on every page: the previous screen's bottom always ends up |
| 39785–39829 | 45 | — | 2 | 2 | `a_page_step_is_the_same_distance_however_old_the_frame_is` | test · A page step names the same content position however old the frame it was measured against. |
| 39831–39872 | 42 | — | 0 | 0 | `a_page_target_lands_inside_the_block_that_contains_it` | test · The page target is named as the painted block that *contains* the target y plus the pixel |
| 39874–39886 | 13 | — | 0 | 1 | `two_page_offsets_are_the_same_only_within_a_sub_pixel` | test · Two offsets name the same position only within the sub-pixel slack a layout round trip can |
| 39888–39909 | 22 | — | 1 | 4 | `animated_page_turn` | The content positions one animated turn passes through, ending on the landing. |
| 39911–39920 | 10 | — | 1 | 1 | `page_frame_steps` | The distance each frame of a turn moved, the first measured from the reader's own position. |
| 39922–39974 | 53 | — | 2 | 1 | `assert_page_turn_is_one_motion` | Assert the three things a page turn has to be, from one place so both directions are held to |
| 39976–40021 | 46 | — | 2 | 2 | `a_page_turn_animates_as_one_decelerating_motion_in_both_directions` | test · A page turn animates as one motion: it starts on the reader, ends on the landing, and slows |
| 40023–40064 | 42 | — | 2 | 4 | `the_old_line_interpolation_slips_after_the_animation_ends` | test · The mechanism this replaced, kept as a test that fails if the fix is undone. |
| 40066–40112 | 47 | — | 3 | 2 | `a_page_up_animates_from_the_reader_onto_the_remembered_position` | test · A page down and the page up that undoes it are inverses, animation included. |
| 40114–40179 | 66 | — | 1 | 1 | `find_bar_columns_leave_a_usable_field_width_on_both_rows` | test · The find bar's two rows walk one column template, so the field -- the only flexible column -- |
| 40181–40224 | 44 | — | 0 | 0 | `a_match_is_split_into_one_segment_per_visual_row` | test · A match that soft-wraps is one outline per visual row, and the row split follows the same |
| 40226–40261 | 36 | — | 1 | 1 | `find_regex_shaded_ranges_cover_the_metacharacters_and_honour_an_escape` | test · The pattern's syntax is shaded one character at a time, and an escape protects what follows. |
| 40263–40297 | 35 | — | 2 | 2 | `a_rows_visible_text_never_contains_a_line_ending` | test · A row's visible text never contains a line ending, which is what lets `range_row_rects` treat |
| 40299–40352 | 54 | — | 0 | 0 | `a_replacement_is_summarised_in_characters` | test · The strip reports a replacement in characters, on both sides of the edit, and only a batch |
| 40354–40365 | 12 | — | 0 | 0 | `rename_edit` | — |
| 40367–40373 | 7 | — | 0 | 0 | `plain_editor_paste_preserves_blank_lines_and_only_normalizes_line_endings` | test |
| 40375–40381 | 7 | — | 0 | 0 | `rename_normalization_trims_only_outer_unicode_whitespace` | test |
| 40383–40398 | 16 | — | 0 | 0 | `rename_selection_replacement_is_utf8_safe_and_collapses_to_new_caret` | test |
| 40400–40427 | 28 | — | 0 | 0 | `spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited_word` | test |
| 40429–40443 | 15 | — | 0 | 0 | `spellcheck_rebase_drops_ranges_crossed_by_deletion` | test |
| 40445–40449 | 5 | — | 0 | 0 | `external_save_suggestion_is_cross_platform_safe` | test |
| 40451–40459 | 9 | — | 0 | 0 | `rename_delete_selection_handles_reverse_selection` | test |
| 40461–40479 | 19 | — | 0 | 0 | `platform_utf16_boundary_adapter_only_repairs_surrogate_split` | test |
| 40481–40498 | 18 | — | 0 | 0 | `selected_character_count_is_utf8_safe_and_normalizes_reverse_selection` | test |
| 40500–40527 | 28 | — | 0 | 0 | `activity_rail_order_keeps_sections_local_and_new_items_stable` | test |
| 40529–40556 | 28 | — | 0 | 0 | `activity_rail_order_retains_hidden_plugin_position_during_visible_reorder` | test |
| 40558–40563 | 6 | — | 0 | 0 | `minimap_wheel_accelerates_and_preserves_native_scroll_direction` | test |
| 40565–40627 | 63 | — | 0 | 0 | `read_aloud_highlight_follows_the_plan_and_an_explicitly_accepted_stale_revision` | test · Iteration 47: answering "Keep Old Text" to the edit-continuity prompt used to stop the |
| 40629–40643 | 15 | — | 0 | 0 | `live_temporary_edits_override_a_persisted_synced_status` | test |
| 40645–40651 | 7 | — | 0 | 0 | `document_scrollbar_progress_uses_stable_whole_document_units` | test |
| 40653–40669 | 17 | — | 0 | 0 | `the_visible_source_lines_account_for_wrapping` | test · Iteration 65: the thumb's extent is measured in the source lines a viewport really shows, not |
| 40671–40736 | 66 | — | 7 | 4 | `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` | test · Iteration 63 correction: the thumb's progress and a drag's target are the two directions of |
| 40738–40748 | 11 | — | 0 | 0 | `a_stable_block_height_is_at_least_one_row` | test · The block height is one definition, and it never collapses to zero — a zero height would divide |
| 40750–40802 | 53 | — | 2 | 2 | `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture` | test · Iteration 47: a wheel gesture must never make the scrollbar thumb or the minimap marker |
| 40804–40854 | 51 | — | 2 | 2 | `editor_scrollbar_frame_units_withhold_a_stale_document_end_claim` | test · Iteration 47: the measured capture supplies the position, but only a capture taken at the |
| 40856–40918 | 63 | — | 1 | 1 | `a_hand_drag_names_its_own_position_and_keeps_the_end_claim` | test · Iteration 63 second correction: while a **hand** owns the editor's scroll, the position is the |
| 40920–40966 | 47 | — | 0 | 2 | `a_block_is_as_tall_as_its_wrapped_lines_paint` | test · Iteration 63 second correction: a block is as tall as its lines **paint**, so a block whose |
| 40968–40977 | 10 | — | 0 | 0 | `pointer_row` | — |
| 40979–40993 | 15 | — | 0 | 0 | `pointer_cell` | One table cell as the pointer sees it. The layout is an empty one: which cell answers for a |
| 40995–41003 | 9 | — | 0 | 0 | `row_bounds` | — |
| 41005–41038 | 34 | — | 0 | 1 | `drag_selection_resolves_the_closest_row_outside_the_painted_band` | test · Iteration 47: a drag-selection must keep resolving a row once the pointer is pulled past the |
| 41040–41085 | 46 | — | 0 | 3 | `a_table_row_answers_with_the_cell_under_the_pointer` | test · Iteration 63: a rendered Markdown table row has no layout of its own — the table places the |
| 41087–41128 | 42 | — | 0 | 0 | `drag_selection_autoscroll_ramps_from_the_viewport_edges` | test · Iteration 47: autoscroll has to ramp in from the band's inner edge, stay off in the middle of |
| 41130–41135 | 6 | — | 0 | 0 | `caret_visibility_scroll_delta_only_moves_after_crossing_viewport_edge` | test |
| 41137–41141 | 5 | — | 0 | 0 | `edit_reveal_never_recenters_a_caret_that_is_already_visible` | test |
| 41143–41153 | 11 | — | 0 | 0 | `platform_text_input_prefers_nonempty_editor_selection_over_collapsed_native_range` | test |
| 41155–41161 | 7 | — | 0 | 0 | `list_prefix_source_positions_map_to_body_visual_column_zero` | test |
| 41163–41169 | 7 | — | 0 | 0 | `rename_double_click_word_range_is_utf8_safe_and_reaches_first_byte` | test |
| 41171–41179 | 9 | — | 0 | 0 | `word_range_utf16_matches_the_rename_segmenter_in_field_offsets` | test |
| 41181–41189 | 9 | — | 0 | 0 | `word_range_utf16_counts_astral_characters_as_surrogate_pairs` | test |
| 41191–41206 | 16 | — | 2 | 2 | `word_range_utf16_stays_inside_the_field_and_on_its_boundaries` | test |
| 41208–41217 | 10 | — | 0 | 0 | `code_block_header_controls_are_owned_only_by_opening_fence` | test |
| 41219–41226 | 8 | — | 0 | 0 | `code_block_copy_range_does_not_skip_source_without_opening_newline` | test |
| 41228–41247 | 20 | — | 0 | 1 | `code_block_rounding_is_stable_when_fence_markers_toggle` | test |
| 41249–41261 | 13 | — | 0 | 0 | `match_centred_window_keeps_the_match_and_spends_the_slack_before_it` | test |
| 41263–41273 | 11 | — | 0 | 0 | `match_centred_window_places_the_match_left_of_centre` | test |
| 41275–41282 | 8 | — | 0 | 0 | `match_centred_window_never_clips_the_front_of_a_long_match` | test |
| 41284–41289 | 6 | — | 0 | 0 | `match_centred_window_clamps_at_the_end_of_the_value` | test |
| 41291–41300 | 10 | — | 0 | 0 | `match_centred_window_refuses_degenerate_inputs` | test |
| 41302–41325 | 24 | — | 3 | 4 | `match_centred_window_is_a_strict_subrange_of_the_value` | test |
| 41332–41334 | 3 | — | 0 | 0 | `close` | — |
| 41336–41345 | 10 | — | 1 | 2 | `chrome` | The chrome a cell adds around its text, which is what the width arithmetic has to account |
| 41347–41364 | 18 | — | 1 | 1 | `table_row_box_widths_fill_the_readable_column_exactly` | test |
| 41366–41383 | 18 | — | 2 | 2 | `table_row_box_widths_never_squeeze_text_below_min_content` | test |
| 41385–41408 | 24 | — | 0 | 0 | `table_row_box_widths_keep_the_columns_in_proportion` | test |
| 41410–41430 | 21 | — | 0 | 0 | `table_row_box_widths_degrade_honestly_when_nothing_fits` | test |
| 41432–41456 | 25 | — | 0 | 0 | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` | test |
| 41458–41491 | 34 | — | 0 | 0 | `table_column_metrics_are_cached_per_table_and_typography` | test |
| 41499–41506 | 8 | — | 0 | 0 | `long_tree_rename_scroll_keeps_caret_inside_viewport` | test |
| 41508–41523 | 16 | — | 0 | 0 | `inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_row` | test · The inline title reuses the tree's rename geometry, but unlike the tree it has no persisted |
| 41525–41543 | 19 | — | 0 | 0 | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` | test · The "line being spoken" heuristic, end to end on the pure parts: a fraction of the audio |
| 41545–41563 | 19 | — | 0 | 0 | `paused_read_aloud_position_is_frozen_at_the_pause` | test · Pausing must freeze the in-chunk position rather than let it keep growing with wall time. |
| 41565–41587 | 23 | — | 0 | 0 | `a_wrap_boundary_byte_opens_the_row_below_it` | test · The band's row is the row the character is *painted* on, and a wrap boundary byte is painted |
| 41589–41600 | 12 | — | 0 | 0 | `spoken_estimate_ignores_the_markup_the_synthesizer_never_sees` | test · The estimate is a *point* now, and it is a point in the **spoken** text. A chunk whose source |
| 41602–41624 | 23 | — | 2 | 2 | `a_scaled_length_carries_the_same_factor_as_the_text_it_holds` | test · A length that has to hold a line of text must carry the same factor that text carries. |
| 41626–41637 | 12 | — | 0 | 0 | `a_scaled_length_is_its_nominal_value_at_the_reference_font_size` | test · The reference interface font size is the setting the dialog's constants were tuned at, so a scaled |
| 41639–41658 | 20 | — | 0 | 2 | `a_scaled_length_grows_with_the_font_size_and_the_zoom` | test · It tracks both controls: the font size through its own clamped scale, the zoom multiplicatively. |
| 41660–41663 | 4 | — | 0 | 0 | `short_inline_title_name_never_scrolls` | test |
| 41665–41693 | 29 | — | 0 | 0 | `a_rename_lane_prefers_its_measured_width_over_its_estimate` | test · A rename lane uses the width it actually painted, and only falls back while no frame has |
| 41695–41711 | 17 | — | 0 | 0 | `an_over_estimated_lane_is_what_left_the_caret_off_the_edge` | test · The measured lane and the estimate disagree in exactly the direction the report described: |
| 41713–41743 | 31 | — | 0 | 0 | `a_selection_highlight_falls_in_one_half_of_the_caret_split` | test · A single-line field's selection highlight falls in exactly one half of the caret split, and |
| 41745–41778 | 34 | — | 0 | 1 | `a_tab_ground_is_the_theme_surface_until_a_label_tints_it` | test · An unlabelled tab is the theme's own surface, byte for byte; a labelled one is a *gentle* |
| 41780–41802 | 23 | — | 0 | 0 | `editor_fullscreen_remembers_whether_read_aloud_was_visible` | test · Editor fullscreen must hide the Read Aloud palette and bring it back only when it was on |
| 41804–41814 | 11 | — | 0 | 0 | `rename_target_preserves_file_extension_but_not_folder_suffixes` | test |
| 41816–41838 | 23 | — | 0 | 0 | `watcher_echo_is_only_recognized_for_matching_delete_create_pair` | test |
| 41840–41885 | 46 | — | 0 | 0 | `same_numeric_tree_version_does_not_reuse_projection_for_a_new_snapshot` | test |
| 41887–41898 | 12 | — | 0 | 0 | `a_flat_preview_collapses_line_breaks_to_single_spaces` | test · The two-line flat row's preview is one line: line breaks become single spaces, and a run of |
| 41900–41925 | 26 | — | 0 | 0 | `a_flat_preview_is_capped_at_128_characters_and_marks_the_cut` | test · The preview is capped by *characters*, and a cut always shows as a trailing ellipsis. |
| 41927–41946 | 20 | — | 0 | 0 | `a_flat_preview_window_is_clamped_to_the_rows_it_has` | test · The warm preview window is anchored on the scroll top and clamped to the row count at both |

<a id="f0-types"></a>

### Types

| Lines | Len | Vis | Kind | Name | Members | Derives | Doc |
| --- | ---: | --- | --- | --- | ---: | --- | --- |
| 898–921 | 24 | — | struct | `EditorPagePath` | 3 | Clone, Copy, Debug | The straight line a page turn travels, named as one scalar offset into one item. |
| 1509–1521 | 13 | — | struct | `FlatPreviewEntry` | 2 | — | One file's cached text preview for the two-line flat list. |
| 1890–1894 | 5 | — | struct | `VaultManagerMenuState` | 2 | Clone, Debug | — |
| 1896–1904 | 9 | pub | struct | `LandingWindow` | 7 | — | — |
| 2562–2567 | 6 | — | enum | `RenameSurface` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 2569–2580 | 12 | — | struct | `RenameEdit` | 8 | Clone, Debug | — |
| 2582–2587 | 6 | — | struct | `ExpectedSelfRename` | 3 | Clone, Debug | — |
| 2589–2608 | 20 | — | struct | `PendingRenamePreview` | 4 | Clone, Debug | The name a rename keeps showing while its filesystem operation is in flight. |
| 2610–2621 | 12 | — | struct | `PendingGitRenameDecision` | 9 | Clone, Debug | — |
| 2623–2629 | 7 | — | struct | `GitRenameInFlight` | 4 | Clone, Debug | — |
| 2631–2640 | 10 | — | enum | `ContextMenuTarget` | 5 | Clone, Debug | — |
| 2642–2648 | 7 | — | struct | `ContextMenuState` | 3 | Clone, Debug | — |
| 2650–2665 | 16 | — | struct | `ContextMenuSpelling` | 2 | Clone, Debug | A spelling request raised by the editor's right-click menu rather than by `Alt+Enter`. |
| 2683–2687 | 5 | — | struct | `PendingSpellSuggestion` | 2 | Clone, Debug | — |
| 2689–2698 | 10 | — | struct | `SpellSuggestionMenu` | 7 | Clone, Debug | — |
| 2700–2704 | 5 | — | enum | `NavigationDisposition` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 2706–2716 | 11 | — | enum | `SettingsSection` | 8 | Clone, Copy, Debug, PartialEq, Eq | — |
| 2759–2765 | 7 | — | enum | `FontSettingTarget` | 4 | Clone, Copy, Debug, PartialEq, Eq | — |
| 2778–2798 | 21 | pub | struct | `SettingsWindow` | 16 | — | Standalone settings root. Settings keep their own presentation state, while every mutatio… |
| 5190–5198 | 9 | — | enum | `ScrollbarKind` | 4 | Clone, Copy, Debug, PartialEq, Eq | — |
| 5200–5204 | 5 | — | struct | `ScrollbarDrag` | 2 | Clone, Copy, Debug | — |
| 5206–5213 | 8 | — | struct | `MinimapPointerGesture` | 3 | Clone, Copy, Debug | — |
| 5215–5219 | 5 | — | enum | `SidebarFileView` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 5221–5226 | 6 | — | enum | `SidebarPanelMode` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 5228–5234 | 7 | — | struct | `TreeDragState` | 4 | Clone, Copy, Debug | — |
| 5236–5240 | 5 | — | enum | `ActivityRailSection` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 5242–5246 | 5 | — | struct | `ActivityRailItem` | 2 | Clone, Debug, PartialEq, Eq | — |
| 5248–5253 | 6 | — | struct | `ActivityRailDragState` | 3 | Clone, Debug | — |
| 5264–5282 | 19 | — | enum | `FileOperationKind` | 4 | Clone, Debug | — |
| 5304–5308 | 5 | — | struct | `PendingFileOperation` | 2 | Clone, Debug | — |
| 5310–5314 | 5 | — | struct | `PendingVaultSwitch` | 3 | — | — |
| 5316–5320 | 5 | — | struct | `ExternalClosePrompt` | 2 | Clone, Debug | — |
| 5322–5327 | 6 | — | struct | `EditorShapedLineLayout` | 3 | Clone | — |
| 5388–5392 | 5 | — | enum | `EditorTextLayout` | 2 | Clone | — |
| 5633–5644 | 12 | — | struct | `EditorBlockLayout` | 5 | Clone | — |
| 5664–5679 | 16 | — | struct | `EditorPointerRowLayout` | 6 | Clone | — |
| 5681–5688 | 8 | — | struct | `EditorPointerCellLayout` | 3 | Clone | One cell of a rendered Markdown table row, as the pointer needs it: where the cell was pa… |
| 5690–5701 | 12 | — | struct | `EditorDragAutoscroll` | 3 | Clone, Copy, Debug | The edge-autoscroll that keeps a drag-selection growing while the pointer is held at (or… |
| 5703–5715 | 13 | — | struct | `PendingEditorBlockLayout` | 3 | Clone | — |
| 5729–5735 | 7 | — | struct | `PendingTransformPreview` | 2 | Clone, Debug | — |
| 5737–5741 | 5 | — | struct | `PluginCommandChoice` | 2 | Clone, Debug | — |
| 5743–5753 | 11 | — | struct | `PluginCommandPicker` | 4 | Clone, Debug | — |
| 5755–5761 | 7 | — | struct | `EditorFontMetricsCache` | 4 | Clone, Debug | — |
| 5763–5770 | 8 | — | struct | `EditorPreparedBlockKey` | 5 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 5772–5775 | 4 | — | struct | `EditorPreparedBlockCacheEntry` | 2 | — | — |
| 5777–5782 | 6 | — | struct | `EditorPreparedBlockCache` | 3 | Default | — |
| 5784–5788 | 5 | — | struct | `EditorShapedLineKey` | 2 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 5790–5793 | 4 | — | struct | `EditorShapedLineCacheEntry` | 2 | — | — |
| 5795–5800 | 6 | — | struct | `EditorShapedLineCache` | 3 | Default | — |
| 5802–5807 | 6 | — | struct | `EditorNumberShapeKey` | 3 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 5809–5812 | 4 | — | struct | `EditorNumberShapeCacheEntry` | 2 | — | — |
| 5814–5819 | 6 | — | struct | `EditorNumberShapeCache` | 3 | Default | — |
| 5821–5826 | 6 | — | struct | `EditorTableMetrics` | 2 | — | Measured pixel widths of one table's columns: the CSS *min-content* and *max-content* wid… |
| 5828–5832 | 5 | — | struct | `EditorTableMetricsEntry` | 3 | — | — |
| 5834–5844 | 11 | — | struct | `EditorTableMetricsCache` | 1 | Default | Caches [`EditorTableMetrics`] per table and per typography. |
| 6090–6097 | 8 | — | struct | `EditorTypographySignature` | 5 | Clone, Debug, PartialEq, Eq | — |
| 6099–6111 | 13 | — | struct | `EditorSurface` | 11 | — | — |
| 6207–6214 | 8 | — | struct | `TreeProjectionCache` | 6 | — | — |
| 6233–6235 | 3 | — | struct | `ControlTooltip` | 1 | — | — |
| 6253–6257 | 5 | — | enum | `FileTooltipPlacement` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 6259–6267 | 9 | — | struct | `FileTooltipOverlay` | 6 | — | — |
| 6269–6278 | 10 | — | struct | `FileTooltipPreview` | 2 | Clone | The wrapped excerpt a file tooltip can carry, with the matched ranges inside `text`. |
| 6280–6282 | 3 | — | struct | `TtsRenderQueueTooltip` | 1 | — | — |
| 6308–6313 | 6 | — | struct | `QueuedTtsRender` | 3 | Clone, Debug | — |
| 6315–6319 | 5 | — | struct | `PendingTtsConsent` | 2 | Clone | — |
| 6321–6328 | 8 | — | enum | `PendingTtsAction` | 2 | Clone | — |
| 6330–6336 | 7 | — | struct | `PendingReadAloudDocumentChange` | 4 | Clone, Copy, Debug | — |
| 6338–6372 | 35 | — | struct | `EditorScrollRequest` | 5 | Clone, Copy, Debug | A queued editor scroll: which source line to bring into view, and where in the viewport it |
| 6374–6391 | 18 | — | enum | `EditorPageTurn` | 3 | Clone, Copy, Debug, Default, PartialEq, Eq | Where a page turn is in its life. |
| 6393–6404 | 12 | — | struct | `CodeCopyConfirmation` | 3 | Clone, Copy, Debug, PartialEq, Eq | A code block whose copy control is showing its confirmation. |
| 6416–6431 | 16 | — | struct | `ReplaceUndoReveal` | 3 | Clone, Copy, Debug | Where a single find-bar replacement wrote, and the revision it produced. |
| 6433–6825 | 393 | pub | struct | `WorkspaceWindow` | 187 | — | — |
| 6827–6836 | 10 | — | enum | `LinkDestination` | 2 | — | What a link under the caret resolves to, decided while the document is still borrowed. |
| 38472–38477 | 6 | — | enum | `RenameWordClass` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 38955–38967 | 13 | — | struct | `EditorScrollbarFrameUnits` | 4 | Clone, Copy, Debug | One frame of editor scrollbar and minimap-viewport geometry, resolved from a single autho… |
| 38969–38991 | 23 | — | enum | `EditorPositionAuthority` | 2 | Clone, Copy, Debug, PartialEq, Eq | Which source names the viewport's **top** this frame. |
| 39601–39613 | 13 | — | struct | `PageSim` | 4 | — | A stand-in for the virtual list: fixed-height blocks, and the item boxes the list would p… |

<a id="f0-members"></a>

### Struct fields and enum variants

Every field and variant, in file order. A struct whose fields are only used together is
a candidate to move out whole; a struct read field-by-field across the file is the one
that keeps everything coupled.

| Owner | Kind | Name | Type | Line | Vis | Doc |
| --- | --- | --- | --- | ---: | --- | --- |
| `EditorPagePath` struct | field | `anchor` | `usize` | 915 | — | The item the whole path is expressed in. Its top is at or above both `from` and `to`. |
| `EditorPagePath` struct | field | `from` | `f32` | 917 | — | The offset into `anchor` the turn starts at, in pixels. |
| `EditorPagePath` struct | field | `to` | `f32` | 919 | — | The offset into `anchor` the turn arrives at, in pixels. |
| `FlatPreviewEntry` struct | field | `modified` | `Option<SystemTime>` | 1517 | — | — |
| `FlatPreviewEntry` struct | field | `preview` | `Option<SharedString>` | 1518 | — | The single-line preview, or `None` when the file could not be read at all. A failure is c… |
| `VaultManagerMenuState` struct | field | `path` | `std::path::PathBuf` | 1892 | — | — |
| `VaultManagerMenuState` struct | field | `position` | `Point<Pixels>` | 1893 | — | — |
| `LandingWindow` struct | field | `settings` | `AppSettings` | 1897 | — | — |
| `LandingWindow` struct | field | `diagnostics` | `bool` | 1898 | — | — |
| `LandingWindow` struct | field | `error` | `Option<String>` | 1899 | — | — |
| `LandingWindow` struct | field | `landing_notice` | `Option<String>` | 1900 | — | — |
| `LandingWindow` struct | field | `target_workspace` | `Option<AnyWindowHandle>` | 1901 | — | — |
| `LandingWindow` struct | field | `vault_manager_menu` | `Option<VaultManagerMenuState>` | 1902 | — | — |
| `LandingWindow` struct | field | `_theme_appearance_subscription` | `gpui::Subscription` | 1903 | — | — |
| `RenameSurface` enum | variant | `Tree` | — | 2564 | — | — |
| `RenameSurface` enum | variant | `Flat` | — | 2565 | — | — |
| `RenameSurface` enum | variant | `Header` | — | 2566 | — | — |
| `RenameEdit` struct | field | `file_id` | `FileId` | 2571 | — | — |
| `RenameEdit` struct | field | `relative_path` | `inkvault_core::VaultRelativePath` | 2572 | — | — |
| `RenameEdit` struct | field | `original_value` | `String` | 2573 | — | — |
| `RenameEdit` struct | field | `value` | `String` | 2574 | — | — |
| `RenameEdit` struct | field | `cursor` | `usize` | 2575 | — | — |
| `RenameEdit` struct | field | `selection_anchor` | `Option<usize>` | 2576 | — | — |
| `RenameEdit` struct | field | `surface` | `RenameSurface` | 2577 | — | — |
| `RenameEdit` struct | field | `focus_editor_after_commit` | `bool` | 2578 | — | Header-only Tab intent: commit the normalized rename, then place the caret at source star… |
| `ExpectedSelfRename` struct | field | `from` | `VaultRelativePath` | 2584 | — | — |
| `ExpectedSelfRename` struct | field | `to` | `VaultRelativePath` | 2585 | — | — |
| `ExpectedSelfRename` struct | field | `allow_reverse` | `bool` | 2586 | — | — |
| `PendingRenamePreview` struct | field | `file_id` | `FileId` | 2601 | — | — |
| `PendingRenamePreview` struct | field | `to` | `VaultRelativePath` | 2602 | — | The destination path; the preview retires once the tree carries this. |
| `PendingRenamePreview` struct | field | `label` | `String` | 2604 | — | The sidebar label. A file keeps its extension, a folder is the new name verbatim. |
| `PendingRenamePreview` struct | field | `stem` | `String` | 2606 | — | The stem the editor's virtual title draws. |
| `PendingGitRenameDecision` struct | field | `generation` | `u64` | 2612 | — | — |
| `PendingGitRenameDecision` struct | field | `file_id` | `FileId` | 2613 | — | — |
| `PendingGitRenameDecision` struct | field | `surface` | `RenameSurface` | 2614 | — | — |
| `PendingGitRenameDecision` struct | field | `original_value` | `String` | 2615 | — | — |
| `PendingGitRenameDecision` struct | field | `from` | `VaultRelativePath` | 2616 | — | — |
| `PendingGitRenameDecision` struct | field | `to` | `VaultRelativePath` | 2617 | — | — |
| `PendingGitRenameDecision` struct | field | `new_stem` | `String` | 2618 | — | — |
| `PendingGitRenameDecision` struct | field | `checking` | `bool` | 2619 | — | — |
| `PendingGitRenameDecision` struct | field | `focus_editor_after_commit` | `bool` | 2620 | — | — |
| `GitRenameInFlight` struct | field | `generation` | `u64` | 2625 | — | — |
| `GitRenameInFlight` struct | field | `from` | `VaultRelativePath` | 2626 | — | — |
| `GitRenameInFlight` struct | field | `to` | `VaultRelativePath` | 2627 | — | — |
| `GitRenameInFlight` struct | field | `baseline` | `VaultTreeSnapshot` | 2628 | — | — |
| `ContextMenuTarget` enum | variant | `Editor` | — | 2633 | — | — |
| `ContextMenuTarget` enum | variant | `Tree` | `(FileId, SidebarFileView)` | 2634 | — | — |
| `ContextMenuTarget` enum | variant | `SidebarSort` | `(SidebarFileView)` | 2635 | — | — |
| `ContextMenuTarget` enum | variant | `Document` | — | 2636 | — | — |
| `ContextMenuTarget` enum | variant | `Tab` | `(TabId)` | 2637 | — | The tab strip. The id is the tab the gesture started on, which is *not* necessarily the |
| `ContextMenuState` struct | field | `position` | `Point<Pixels>` | 2644 | — | — |
| `ContextMenuState` struct | field | `target` | `ContextMenuTarget` | 2645 | — | — |
| `ContextMenuState` struct | field | `spelling` | `Option<ContextMenuSpelling>` | 2646 | — | Set when the editor menu was opened over a misspelled word. |
| `ContextMenuSpelling` struct | field | `request` | `SpellSuggestionRequest` | 2658 | — | — |
| `ContextMenuSpelling` struct | field | `suggestions` | `Arc<[String]>` | 2659 | — | The corrections known for the word before the menu was built. |
| `PendingSpellSuggestion` struct | field | `request` | `SpellSuggestionRequest` | 2685 | — | — |
| `PendingSpellSuggestion` struct | field | `anchor` | `Point<Pixels>` | 2686 | — | — |
| `SpellSuggestionMenu` struct | field | `document_id` | `DocumentId` | 2691 | — | — |
| `SpellSuggestionMenu` struct | field | `revision` | `Revision` | 2692 | — | — |
| `SpellSuggestionMenu` struct | field | `source_range` | `Range<SourceOffset>` | 2693 | — | — |
| `SpellSuggestionMenu` struct | field | `word` | `String` | 2694 | — | — |
| `SpellSuggestionMenu` struct | field | `suggestions` | `Arc<[String]>` | 2695 | — | — |
| `SpellSuggestionMenu` struct | field | `selected_index` | `usize` | 2696 | — | — |
| `SpellSuggestionMenu` struct | field | `anchor` | `Point<Pixels>` | 2697 | — | — |
| `NavigationDisposition` enum | variant | `CurrentTab` | — | 2702 | — | — |
| `NavigationDisposition` enum | variant | `NewTab` | — | 2703 | — | — |
| `SettingsSection` enum | variant | `General` | — | 2708 | — | — |
| `SettingsSection` enum | variant | `Appearance` | — | 2709 | — | — |
| `SettingsSection` enum | variant | `Interface` | — | 2710 | — | — |
| `SettingsSection` enum | variant | `Editor` | — | 2711 | — | — |
| `SettingsSection` enum | variant | `FilesAndLinks` | — | 2712 | — | — |
| `SettingsSection` enum | variant | `Hotkeys` | — | 2713 | — | — |
| `SettingsSection` enum | variant | `CorePlugins` | — | 2714 | — | — |
| `SettingsSection` enum | variant | `CommunityPlugins` | — | 2715 | — | — |
| `FontSettingTarget` enum | variant | `Interface` | — | 2761 | — | — |
| `FontSettingTarget` enum | variant | `Tree` | — | 2762 | — | — |
| `FontSettingTarget` enum | variant | `Editor` | — | 2763 | — | — |
| `FontSettingTarget` enum | variant | `Code` | — | 2764 | — | — |
| `SettingsWindow` struct | field | `settings` | `AppSettings` | 2782 | — | — |
| `SettingsWindow` struct | field | `section` | `SettingsSection` | 2783 | — | — |
| `SettingsWindow` struct | field | `tree_sort` | `TreeSortMode` | 2784 | — | — |
| `SettingsWindow` struct | field | `available_fonts` | `Vec<String>` | 2785 | — | — |
| `SettingsWindow` struct | field | `font_picker` | `Option<FontSettingTarget>` | 2786 | — | — |
| `SettingsWindow` struct | field | `font_picker_list` | `ListState` | 2787 | — | — |
| `SettingsWindow` struct | field | `font_catalog_loading` | `bool` | 2788 | — | — |
| `SettingsWindow` struct | field | `target_workspace` | `AnyWindowHandle` | 2789 | — | — |
| `SettingsWindow` struct | field | `plugin_store` | `PluginStore` | 2790 | — | — |
| `SettingsWindow` struct | field | `plugin_catalog` | `PluginCatalog` | 2791 | — | — |
| `SettingsWindow` struct | field | `plugin_operation_in_flight` | `bool` | 2792 | — | — |
| `SettingsWindow` struct | field | `plugin_status` | `Option<String>` | 2793 | — | — |
| `SettingsWindow` struct | field | `theme_preview_original` | `Option<ThemeSelection>` | 2794 | — | — |
| `SettingsWindow` struct | field | `theme_operation_in_flight` | `bool` | 2795 | — | — |
| `SettingsWindow` struct | field | `theme_status` | `Option<String>` | 2796 | — | — |
| `SettingsWindow` struct | field | `_theme_appearance_subscription` | `gpui::Subscription` | 2797 | — | — |
| `ScrollbarKind` enum | variant | `Tree` | — | 5192 | — | — |
| `ScrollbarKind` enum | variant | `Editor` | — | 5193 | — | — |
| `ScrollbarKind` enum | variant | `GitHistory` | — | 5194 | — | — |
| `ScrollbarKind` enum | variant | `RightPane` | — | 5195 | — | The right pane's outline list. A separate kind rather than a reuse of `Tree` because the… |
| `ScrollbarDrag` struct | field | `kind` | `ScrollbarKind` | 5202 | — | — |
| `ScrollbarDrag` struct | field | `pointer_delta` | `f32` | 5203 | — | — |
| `MinimapPointerGesture` struct | field | `press_y` | `f32` | 5208 | — | — |
| `MinimapPointerGesture` struct | field | `grab_offset_fraction` | `f32` | 5209 | — | Where in the band the reader took hold, as a panel fraction. The drag keeps that point un… |
| `MinimapPointerGesture` struct | field | `dragging` | `bool` | 5212 | — | — |
| `SidebarFileView` enum | variant | `Tree` | — | 5217 | — | — |
| `SidebarFileView` enum | variant | `Flat` | — | 5218 | — | — |
| `SidebarPanelMode` enum | variant | `Tree` | — | 5223 | — | — |
| `SidebarPanelMode` enum | variant | `FlatFiles` | — | 5224 | — | — |
| `SidebarPanelMode` enum | variant | `GitChanges` | — | 5225 | — | — |
| `TreeDragState` struct | field | `file_id` | `FileId` | 5230 | — | — |
| `TreeDragState` struct | field | `origin` | `Point<Pixels>` | 5231 | — | — |
| `TreeDragState` struct | field | `dragging` | `bool` | 5232 | — | — |
| `TreeDragState` struct | field | `view` | `SidebarFileView` | 5233 | — | — |
| `ActivityRailSection` enum | variant | `System` | — | 5238 | — | — |
| `ActivityRailSection` enum | variant | `Community` | — | 5239 | — | — |
| `ActivityRailItem` struct | field | `section` | `ActivityRailSection` | 5244 | — | — |
| `ActivityRailItem` struct | field | `key` | `String` | 5245 | — | — |
| `ActivityRailDragState` struct | field | `item` | `ActivityRailItem` | 5250 | — | — |
| `ActivityRailDragState` struct | field | `origin` | `Point<Pixels>` | 5251 | — | — |
| `ActivityRailDragState` struct | field | `dragging` | `bool` | 5252 | — | — |
| `FileOperationKind` enum | variant | `Rename` | `{ from: VaultRelativePath, new_stem: String }` | 5266 | — | — |
| `FileOperationKind` enum | variant | `GitRename` | `{ from: VaultRelativePath, to: VaultRelativePath }` | 5270 | — | — |
| `FileOperationKind` enum | variant | `Move` | `{ from: VaultRelativePath, destination: Option<VaultRelativePath> }` | 5274 | — | — |
| `FileOperationKind` enum | variant | `Trash` | `{ from: VaultRelativePath, affected_files: Vec<FileId> }` | 5278 | — | — |
| `PendingFileOperation` struct | field | `kind` | `FileOperationKind` | 5306 | — | — |
| `PendingFileOperation` struct | field | `waiting_for_save` | `HashSet<DocumentId>` | 5307 | — | — |
| `PendingVaultSwitch` struct | field | `path` | `std::path::PathBuf` | 5311 | — | — |
| `PendingVaultSwitch` struct | field | `window` | `AnyWindowHandle` | 5312 | — | — |
| `PendingVaultSwitch` struct | field | `waiting_for_save` | `HashSet<DocumentId>` | 5313 | — | — |
| `ExternalClosePrompt` struct | field | `relative_path` | `VaultRelativePath` | 5318 | — | — |
| `ExternalClosePrompt` struct | field | `waiting` | `bool` | 5319 | — | — |
| `EditorShapedLineLayout` struct | field | `line` | `Arc<ShapedLine>` | 5324 | — | — |
| `EditorShapedLineLayout` struct | field | `bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 5325 | — | — |
| `EditorShapedLineLayout` struct | field | `line_height` | `Pixels` | 5326 | — | — |
| `EditorTextLayout` enum | variant | `Rich` | `(TextLayout)` | 5390 | — | — |
| `EditorTextLayout` enum | variant | `Shaped` | `(EditorShapedLineLayout)` | 5391 | — | — |
| `EditorBlockLayout` struct | field | `map` | `Arc<DisplayMap>` | 5635 | — | Keep the immutable display-map owner instead of cloning a `VisualBlock` (and all of its |
| `EditorBlockLayout` struct | field | `block_index` | `usize` | 5638 | — | — |
| `EditorBlockLayout` struct | field | `line_index` | `usize` | 5639 | — | — |
| `EditorBlockLayout` struct | field | `layout` | `EditorTextLayout` | 5640 | — | — |
| `EditorBlockLayout` struct | field | `visible_offset` | `usize` | 5641 | — | Byte offset in the block's visible text where this shaped layout begins. Hanging-list |
| `EditorPointerRowLayout` struct | field | `bounds` | `Bounds<Pixels>` | 5666 | — | — |
| `EditorPointerRowLayout` struct | field | `block_index` | `usize` | 5667 | — | — |
| `EditorPointerRowLayout` struct | field | `line_index` | `usize` | 5668 | — | — |
| `EditorPointerRowLayout` struct | field | `layout` | `Option<EditorTextLayout>` | 5669 | — | — |
| `EditorPointerRowLayout` struct | field | `visible_offset` | `usize` | 5670 | — | — |
| `EditorPointerRowLayout` struct | field | `cells` | `Rc<RefCell<Vec<EditorPointerCellLayout>>>` | 5671 | — | One entry per cell of a rendered Markdown table row, in column order; empty otherwise. |
| `EditorPointerCellLayout` struct | field | `bounds` | `Bounds<Pixels>` | 5685 | — | — |
| `EditorPointerCellLayout` struct | field | `layout` | `EditorTextLayout` | 5686 | — | — |
| `EditorPointerCellLayout` struct | field | `visible_offset` | `usize` | 5687 | — | — |
| `EditorDragAutoscroll` struct | field | `velocity` | `f32` | 5694 | — | Signed pixels per tick; positive scrolls the document forward (the viewport moves down). |
| `EditorDragAutoscroll` struct | field | `pointer` | `Point<Pixels>` | 5696 | — | The pointer position the selection keeps being extended to. The pointer does not have to… |
| `EditorDragAutoscroll` struct | field | `generation` | `u64` | 5699 | — | Identifies the owning gesture; a newer gesture retires an older task. |
| `PendingEditorBlockLayout` struct | field | `layout` | `Option<EditorTextLayout>` | 5705 | — | The row's own text layout, when the row is one run of text. `None` for a rendered Markdown |
| `PendingEditorBlockLayout` struct | field | `visible_offset` | `usize` | 5708 | — | — |
| `PendingEditorBlockLayout` struct | field | `cells` | `Rc<RefCell<Vec<EditorPointerCellLayout>>>` | 5709 | — | One entry per cell of a rendered Markdown table row; empty for every other row. |
| `PendingTransformPreview` struct | field | `plan` | `TransformPlan` | 5731 | — | — |
| `PendingTransformPreview` struct | field | `rows` | `Arc<[crate::plugins::transform::TransformPreviewRow]>` | 5732 | — | Aligned side-by-side rows. One row is one *change*, so a deleted line carries a `None` af… |
| `PluginCommandChoice` struct | field | `id` | `String` | 5739 | — | — |
| `PluginCommandChoice` struct | field | `title` | `String` | 5740 | — | — |
| `PluginCommandPicker` struct | field | `plugin_id` | `String` | 5745 | — | — |
| `PluginCommandPicker` struct | field | `plugin_name` | `String` | 5746 | — | — |
| `PluginCommandPicker` struct | field | `target_file_name` | `Option<String>` | 5747 | — | Full file name of the document the chosen command will transform. |
| `PluginCommandPicker` struct | field | `commands` | `Vec<PluginCommandChoice>` | 5752 | — | — |
| `EditorFontMetricsCache` struct | field | `family` | `String` | 5757 | — | — |
| `EditorFontMetricsCache` struct | field | `pixel_size` | `f32` | 5758 | — | — |
| `EditorFontMetricsCache` struct | field | `ch_advance` | `f32` | 5759 | — | — |
| `EditorFontMetricsCache` struct | field | `space_advance` | `f32` | 5760 | — | — |
| `EditorPreparedBlockKey` struct | field | `document_id` | `DocumentId` | 5765 | — | — |
| `EditorPreparedBlockKey` struct | field | `revision` | `Revision` | 5766 | — | — |
| `EditorPreparedBlockKey` struct | field | `projection_generation` | `u64` | 5767 | — | — |
| `EditorPreparedBlockKey` struct | field | `block_index` | `usize` | 5768 | — | — |
| `EditorPreparedBlockKey` struct | field | `theme_generation` | `u64` | 5769 | — | — |
| `EditorPreparedBlockCacheEntry` struct | field | `prepared` | `Arc<editor_block::PreparedBlock>` | 5773 | — | — |
| `EditorPreparedBlockCacheEntry` struct | field | `stamp` | `u64` | 5774 | — | — |
| `EditorPreparedBlockCache` struct | field | `entries` | `HashMap<EditorPreparedBlockKey, EditorPreparedBlockCacheEntry>` | 5779 | — | — |
| `EditorPreparedBlockCache` struct | field | `lru` | `VecDeque<(EditorPreparedBlockKey, u64)>` | 5780 | — | — |
| `EditorPreparedBlockCache` struct | field | `clock` | `u64` | 5781 | — | — |
| `EditorShapedLineKey` struct | field | `prepared` | `EditorPreparedBlockKey` | 5786 | — | — |
| `EditorShapedLineKey` struct | field | `typography_generation` | `u64` | 5787 | — | — |
| `EditorShapedLineCacheEntry` struct | field | `line` | `Arc<ShapedLine>` | 5791 | — | — |
| `EditorShapedLineCacheEntry` struct | field | `stamp` | `u64` | 5792 | — | — |
| `EditorShapedLineCache` struct | field | `entries` | `HashMap<EditorShapedLineKey, EditorShapedLineCacheEntry>` | 5797 | — | — |
| `EditorShapedLineCache` struct | field | `lru` | `VecDeque<(EditorShapedLineKey, u64)>` | 5798 | — | — |
| `EditorShapedLineCache` struct | field | `clock` | `u64` | 5799 | — | — |
| `EditorNumberShapeKey` struct | field | `value` | `usize` | 5804 | — | — |
| `EditorNumberShapeKey` struct | field | `typography_generation` | `u64` | 5805 | — | — |
| `EditorNumberShapeKey` struct | field | `theme_generation` | `u64` | 5806 | — | — |
| `EditorNumberShapeCacheEntry` struct | field | `line` | `Arc<ShapedLine>` | 5810 | — | — |
| `EditorNumberShapeCacheEntry` struct | field | `stamp` | `u64` | 5811 | — | — |
| `EditorNumberShapeCache` struct | field | `entries` | `HashMap<EditorNumberShapeKey, EditorNumberShapeCacheEntry>` | 5816 | — | — |
| `EditorNumberShapeCache` struct | field | `lru` | `VecDeque<(EditorNumberShapeKey, u64)>` | 5817 | — | — |
| `EditorNumberShapeCache` struct | field | `clock` | `u64` | 5818 | — | — |
| `EditorTableMetrics` struct | field | `min` | `Vec<f32>` | 5824 | — | — |
| `EditorTableMetrics` struct | field | `max` | `Vec<f32>` | 5825 | — | — |
| `EditorTableMetricsEntry` struct | field | `columns` | `Arc<MarkdownTableColumns>` | 5829 | — | — |
| `EditorTableMetricsEntry` struct | field | `typography_generation` | `u64` | 5830 | — | — |
| `EditorTableMetricsEntry` struct | field | `metrics` | `Arc<EditorTableMetrics>` | 5831 | — | — |
| `EditorTableMetricsCache` struct | field | `entries` | `Vec<EditorTableMetricsEntry>` | 5843 | — | — |
| `EditorTypographySignature` struct | field | `editor_font_family` | `String` | 6092 | — | — |
| `EditorTypographySignature` struct | field | `code_font_family` | `String` | 6093 | — | — |
| `EditorTypographySignature` struct | field | `font_size_bits` | `u32` | 6094 | — | — |
| `EditorTypographySignature` struct | field | `ui_zoom_bits` | `u32` | 6095 | — | — |
| `EditorTypographySignature` struct | field | `reading_mode` | `bool` | 6096 | — | — |
| `EditorSurface` struct | field | `workspace` | `WeakEntity<WorkspaceWindow>` | 6100 | — | — |
| `EditorSurface` struct | field | `font_metrics_cache` | `Option<EditorFontMetricsCache>` | 6101 | — | — |
| `EditorSurface` struct | field | `prepared_blocks` | `Rc<RefCell<EditorPreparedBlockCache>>` | 6102 | — | — |
| `EditorSurface` struct | field | `shaped_lines` | `Rc<RefCell<EditorShapedLineCache>>` | 6103 | — | — |
| `EditorSurface` struct | field | `number_lines` | `Rc<RefCell<EditorNumberShapeCache>>` | 6104 | — | — |
| `EditorSurface` struct | field | `table_metrics` | `Rc<RefCell<EditorTableMetricsCache>>` | 6105 | — | — |
| `EditorSurface` struct | field | `viewport_scene` | `crate::ui::editor_viewport_paint::ViewportScene` | 6106 | — | — |
| `EditorSurface` struct | field | `last_projection` | `Option<Arc<DisplayMap>>` | 6107 | — | — |
| `EditorSurface` struct | field | `projection_generation` | `u64` | 6108 | — | — |
| `EditorSurface` struct | field | `typography_signature` | `Option<EditorTypographySignature>` | 6109 | — | — |
| `EditorSurface` struct | field | `typography_generation` | `u64` | 6110 | — | — |
| `TreeProjectionCache` struct | field | `tree_version` | `u64` | 6208 | — | — |
| `TreeProjectionCache` struct | field | `tree_nodes` | `Arc<[inkvault_core::vault::VaultNode]>` | 6209 | — | — |
| `TreeProjectionCache` struct | field | `sort_mode` | `TreeSortMode` | 6210 | — | — |
| `TreeProjectionCache` struct | field | `expanded_epoch` | `u64` | 6211 | — | — |
| `TreeProjectionCache` struct | field | `manual_epoch` | `u64` | 6212 | — | — |
| `TreeProjectionCache` struct | field | `rows` | `Arc<[VisibleTreeRow]>` | 6213 | — | — |
| `ControlTooltip` struct | field | `text` | `SharedString` | 6234 | — | — |
| `FileTooltipPlacement` enum | variant | `Sidebar` | — | 6255 | — | — |
| `FileTooltipPlacement` enum | variant | `Breadcrumb` | — | 6256 | — | — |
| `FileTooltipOverlay` struct | field | `key` | `String` | 6260 | — | — |
| `FileTooltipOverlay` struct | field | `headline` | `SharedString` | 6261 | — | — |
| `FileTooltipOverlay` struct | field | `details` | `Vec<SharedString>` | 6262 | — | — |
| `FileTooltipOverlay` struct | field | `preview` | `Option<FileTooltipPreview>` | 6263 | — | Optional wrapped, match-highlighted excerpt of the note, shown under the details. |
| `FileTooltipOverlay` struct | field | `anchor` | `Point<Pixels>` | 6265 | — | — |
| `FileTooltipOverlay` struct | field | `placement` | `FileTooltipPlacement` | 6266 | — | — |
| `FileTooltipPreview` struct | field | `text` | `SharedString` | 6276 | — | — |
| `FileTooltipPreview` struct | field | `highlights` | `Vec<Range<usize>>` | 6277 | — | — |
| `TtsRenderQueueTooltip` struct | field | `lines` | `Vec<SharedString>` | 6281 | — | — |
| `QueuedTtsRender` struct | field | `file_name` | `String` | 6310 | — | — |
| `QueuedTtsRender` struct | field | `total` | `usize` | 6311 | — | — |
| `QueuedTtsRender` struct | field | `request` | `RecordingRequest` | 6312 | — | — |
| `PendingTtsConsent` struct | field | `backend` | `PluginTtsBackend` | 6317 | — | — |
| `PendingTtsConsent` struct | field | `action` | `PendingTtsAction` | 6318 | — | — |
| `PendingTtsAction` enum | variant | `Playback` | `(inkvault_core::speech::SpeechPlan)` | 6323 | — | — |
| `PendingTtsAction` enum | variant | `Recording` | `{ plan: inkvault_core::speech::SpeechPlan, file_name: String }` | 6324 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `document_id` | `DocumentId` | 6332 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `observed_revision` | `Revision` | 6333 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `resume_source` | `SourceOffset` | 6334 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `resume_after_keep` | `bool` | 6335 | — | — |
| `EditorScrollRequest` struct | field | `source_line` | `usize` | 6346 | — | — |
| `EditorScrollRequest` struct | field | `centred` | `bool` | 6347 | — | Land the line in the middle of the viewport instead of against its top edge. A find hit r… |
| `EditorScrollRequest` struct | field | `centre_offset` | `Option<usize>` | 6351 | — | The source byte whose **visual row** has to end up centred, for a centred request that is… |
| `EditorScrollRequest` struct | field | `landing` | `Option<ListOffset>` | 6356 | — | Land *exactly* here on the final frame, instead of on the line the interpolation ends at. |
| `EditorScrollRequest` struct | field | `path` | `Option<EditorPagePath>` | 6363 | — | The straight pixel line a page turn travels, when the turn has one to travel. |
| `EditorPageTurn` enum | variant | `Idle` | — | 6384 | — | No page turn in flight. |
| `EditorPageTurn` enum | variant | `Travelling` | — | 6387 | — | The tween is running. |
| `EditorPageTurn` enum | variant | `Landed` | — | 6389 | — | The tween has landed and the history has not been settled against the real position yet. |
| `CodeCopyConfirmation` struct | field | `document_id` | `DocumentId` | 6401 | — | — |
| `CodeCopyConfirmation` struct | field | `block_index` | `usize` | 6402 | — | — |
| `CodeCopyConfirmation` struct | field | `token` | `u64` | 6403 | — | — |
| `ReplaceUndoReveal` struct | field | `document_id` | `DocumentId` | 6428 | — | — |
| `ReplaceUndoReveal` struct | field | `revision` | `Revision` | 6429 | — | — |
| `ReplaceUndoReveal` struct | field | `offset` | `SourceOffset` | 6430 | — | — |
| `WorkspaceWindow` struct | field | `app` | `AppModel` | 6434 | — | — |
| `WorkspaceWindow` struct | field | `vault` | `VaultModel` | 6435 | — | — |
| `WorkspaceWindow` struct | field | `vault_metadata` | `VaultMetadata` | 6436 | — | — |
| `WorkspaceWindow` struct | field | `editor` | `EditorViewState` | 6437 | — | — |
| `WorkspaceWindow` struct | field | `search` | `SearchState` | 6438 | — | — |
| `WorkspaceWindow` struct | field | `find` | `FindState` | 6439 | — | — |
| `WorkspaceWindow` struct | field | `find_worker` | `FindWorker` | 6440 | — | — |
| `WorkspaceWindow` struct | field | `events_tx` | `Sender<AppEvent>` | 6441 | — | — |
| `WorkspaceWindow` struct | field | `events_rx` | `Receiver<AppEvent>` | 6442 | — | — |
| `WorkspaceWindow` struct | field | `index_writer` | `IndexWriter` | 6443 | — | — |
| `WorkspaceWindow` struct | field | `search_worker` | `SearchWorker` | 6444 | — | — |
| `WorkspaceWindow` struct | field | `search_highlight_worker` | `SearchHighlightWorker` | 6445 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_worker` | `SpellcheckWorker` | 6446 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_requested` | `Option<(DocumentId, Revision)>` | 6447 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_document` | `Option<DocumentId>` | 6448 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_revision` | `Option<Revision>` | 6449 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_ranges` | `Arc<[Range<SourceOffset>]>` | 6450 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_suggestions` | `HashMap<String, Arc<[String]>>` | 6451 | — | The corrections for the words the last completed spell-check pass flagged, keyed by the w… |
| `WorkspaceWindow` struct | field | `spellcheck_last_error` | `Option<String>` | 6466 | — | — |
| `WorkspaceWindow` struct | field | `spell_suggestion_pending` | `Option<PendingSpellSuggestion>` | 6467 | — | — |
| `WorkspaceWindow` struct | field | `spell_suggestion_menu` | `Option<SpellSuggestionMenu>` | 6468 | — | — |
| `WorkspaceWindow` struct | field | `save_worker` | `SaveWorker` | 6469 | — | — |
| `WorkspaceWindow` struct | field | `git_worker` | `GitWorker` | 6470 | — | — |
| `WorkspaceWindow` struct | field | `git` | `GitUiState` | 6471 | — | — |
| `WorkspaceWindow` struct | field | `minimap_worker` | `MinimapWorker` | 6472 | — | — |
| `WorkspaceWindow` struct | field | `inline_image_worker` | `InlineImageWorker` | 6473 | — | — |
| `WorkspaceWindow` struct | field | `inline_image_cache` | `Rc<RefCell<InlineImageCache>>` | 6474 | — | — |
| `WorkspaceWindow` struct | field | `plugin_catalog` | `PluginCatalog` | 6475 | — | — |
| `WorkspaceWindow` struct | field | `plugin_worker` | `PluginWorker` | 6476 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud` | `ReadAloudState` | 6477 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_worker` | `ReadAloudWorker` | 6478 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recorder` | `ReadAloudRecorder` | 6479 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recording` | `RecordingState` | 6480 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recording_name` | `Option<String>` | 6481 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_render_queue` | `VecDeque<QueuedTtsRender>` | 6482 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_backend` | `SpeechBackend` | 6483 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_panel_open` | `bool` | 6484 | — | Central floating Read Aloud launch/control palette opened from the activity rail. |
| `WorkspaceWindow` struct | field | `read_aloud_panel_was_open` | `bool` | 6486 | — | Remembered Read Aloud palette visibility across an editor-fullscreen period. Focus mode is |
| `WorkspaceWindow` struct | field | `read_aloud_follow_caret` | `Option<SourceOffset>` | 6491 | — | The caret offset Read Aloud follow last placed, while it owns the caret. The pump compares |
| `WorkspaceWindow` struct | field | `read_aloud_chunk_started_at` | `Option<Instant>` | 6494 | — | When the currently audible chunk started, and which chunk it was. Together with the chunk… |
| `WorkspaceWindow` struct | field | `read_aloud_started_index` | `Option<usize>` | 6503 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_chunk_elapsed` | `Duration` | 6504 | — | Audible time already accumulated inside the current chunk, i.e. the position the audio wi… |
| `WorkspaceWindow` struct | field | `read_aloud_pause_started_at` | `Option<Instant>` | 6507 | — | `Some` exactly while the session is paused, so the running anchor is known to be stopped. |
| `WorkspaceWindow` struct | field | `read_aloud_offset` | `Option<(DocumentId, Revision, SourceOffset)>` | 6509 | — | Cached estimate of the source offset Read Aloud is speaking right now, with the document… |
| `WorkspaceWindow` struct | field | `read_aloud_settings_open` | `bool` | 6517 | — | Detailed provider/chunk/buffer settings shown in the ordinary left sidebar. |
| `WorkspaceWindow` struct | field | `sidebar_panel_mode` | `SidebarPanelMode` | 6519 | — | — |
| `WorkspaceWindow` struct | field | `pending_tts_consent` | `Option<PendingTtsConsent>` | 6520 | — | — |
| `WorkspaceWindow` struct | field | `pending_read_aloud_document_change` | `Option<PendingReadAloudDocumentChange>` | 6521 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_accepted_stale_revision` | `Option<(DocumentId, Revision)>` | 6522 | — | — |
| `WorkspaceWindow` struct | field | `plugin_request_generation` | `u64` | 6523 | — | — |
| `WorkspaceWindow` struct | field | `plugin_in_flight` | `Option<u64>` | 6524 | — | — |
| `WorkspaceWindow` struct | field | `plugin_preview_build_in_flight` | `Option<u64>` | 6525 | — | — |
| `WorkspaceWindow` struct | field | `plugin_fault_counts` | `HashMap<String, u8>` | 6526 | — | — |
| `WorkspaceWindow` struct | field | `plugin_session_blocked` | `HashSet<String>` | 6527 | — | — |
| `WorkspaceWindow` struct | field | `plugin_command_picker` | `Option<PluginCommandPicker>` | 6528 | — | — |
| `WorkspaceWindow` struct | field | `pending_transform_preview` | `Option<PendingTransformPreview>` | 6529 | — | — |
| `WorkspaceWindow` struct | field | `transform_diff_list` | `ListState` | 6530 | — | — |
| `WorkspaceWindow` struct | field | `minimap_generation` | `u64` | 6531 | — | — |
| `WorkspaceWindow` struct | field | `minimap_observed_signature` | `Option<(DocumentId, Revision, usize)>` | 6532 | — | — |
| `WorkspaceWindow` struct | field | `minimap_dispatched_signature` | `Option<(DocumentId, Revision, usize)>` | 6533 | — | — |
| `WorkspaceWindow` struct | field | `minimap_dispatch_due` | `Option<Instant>` | 6534 | — | — |
| `WorkspaceWindow` struct | field | `minimap_snapshot` | `Option<Arc<MinimapSnapshot>>` | 6535 | — | — |
| `WorkspaceWindow` struct | field | `minimap_texture_cache` | `Rc<RefCell<crate::ui::minimap::MinimapTextureCache>>` | 6536 | — | — |
| `WorkspaceWindow` struct | field | `minimap_interaction_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 6537 | — | Exact painted hit surface. Minimap gestures must not borrow editor-list bounds because the |
| `WorkspaceWindow` struct | field | `inline_title_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 6540 | — | Exact painted width of the virtual filename row. The inline title reuses the file-tree |
| `WorkspaceWindow` struct | field | `rename_lane_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 6546 | — | Exact painted width of the rename lane in whichever file list is on screen. |
| `WorkspaceWindow` struct | field | `minimap_pointer_gesture` | `Option<MinimapPointerGesture>` | 6555 | — | — |
| `WorkspaceWindow` struct | field | `minimap_scroll_generation` | `u64` | 6556 | — | — |
| `WorkspaceWindow` struct | field | `font_catalog` | `FontCatalogWorker` | 6557 | — | — |
| `WorkspaceWindow` struct | field | `font_catalog_loading` | `bool` | 6558 | — | — |
| `WorkspaceWindow` struct | field | `focus_handle` | `FocusHandle` | 6559 | — | — |
| `WorkspaceWindow` struct | field | `tree_list` | `ListState` | 6560 | — | — |
| `WorkspaceWindow` struct | field | `tree_list_ids` | `Vec<FileId>` | 6561 | — | — |
| `WorkspaceWindow` struct | field | `tree_projection_cache` | `Option<TreeProjectionCache>` | 6562 | — | — |
| `WorkspaceWindow` struct | field | `tree_expanded_epoch` | `u64` | 6563 | — | — |
| `WorkspaceWindow` struct | field | `tree_manual_epoch` | `u64` | 6564 | — | — |
| `WorkspaceWindow` struct | field | `flat_manual_epoch` | `u64` | 6565 | — | — |
| `WorkspaceWindow` struct | field | `flat_list` | `ListState` | 6566 | — | — |
| `WorkspaceWindow` struct | field | `flat_list_ids` | `Vec<FileId>` | 6567 | — | — |
| `WorkspaceWindow` struct | field | `flat_preview_cache` | `Rc<RefCell<HashMap<VaultRelativePath, FlatPreviewEntry>>>` | 6568 | — | Cached one-line text previews for the two-line flat list, keyed by relative path. |
| `WorkspaceWindow` struct | field | `flat_preview_in_flight` | `HashSet<VaultRelativePath>` | 6575 | — | The paths whose preview read is currently in flight. |
| `WorkspaceWindow` struct | field | `search_results_list` | `ListState` | 6582 | — | Virtual list backing the sidebar search results. A 500-hit search must not materialize 500 |
| `WorkspaceWindow` struct | field | `search_results_revealed` | `Option<(u64, usize)>` | 6586 | — | The `(result epoch, search.selected)` pair the results list was last scrolled for. Keying… |
| `WorkspaceWindow` struct | field | `pending_sidebar_reveal` | `Option<FileId>` | 6590 | — | — |
| `WorkspaceWindow` struct | field | `pending_sidebar_reveal_center` | `bool` | 6591 | — | — |
| `WorkspaceWindow` struct | field | `deferred_session_dirty` | `bool` | 6592 | — | A session capture+persist a sidebar scroll handler asked for but may not perform itself. |
| `WorkspaceWindow` struct | field | `pending_replace_undo_reveal` | `Option<ReplaceUndoReveal>` | 6600 | — | Where a single find-bar replacement wrote; consumed by the next Undo (see [`ReplaceUndoRe… |
| `WorkspaceWindow` struct | field | `pending_tree_scroll_restore` | `Option<VaultRelativePath>` | 6602 | — | — |
| `WorkspaceWindow` struct | field | `pending_flat_scroll_restore` | `Option<VaultRelativePath>` | 6603 | — | — |
| `WorkspaceWindow` struct | field | `last_sidebar_view_state_capture` | `Option<Instant>` | 6604 | — | — |
| `WorkspaceWindow` struct | field | `index_health_in_flight` | `bool` | 6605 | — | — |
| `WorkspaceWindow` struct | field | `index_health_due` | `Option<Instant>` | 6606 | — | — |
| `WorkspaceWindow` struct | field | `tree_drag` | `Option<TreeDragState>` | 6607 | — | — |
| `WorkspaceWindow` struct | field | `activity_rail_drag` | `Option<ActivityRailDragState>` | 6608 | — | — |
| `WorkspaceWindow` struct | field | `editor_surface` | `Entity<EditorSurface>` | 6609 | — | — |
| `WorkspaceWindow` struct | field | `editor_list` | `ListState` | 6610 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_document` | `Option<DocumentId>` | 6611 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_revision` | `Option<Revision>` | 6612 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_reveal_line` | `usize` | 6613 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_reveal_spans` | `Vec<Range<SourceOffset>>` | 6614 | — | — |
| `WorkspaceWindow` struct | field | `editor_page_anchors` | `Vec<ListOffset>` | 6615 | — | The page positions a page turn has visited, oldest first. The last entry is where the rea… |
| `WorkspaceWindow` struct | field | `editor_page_turn` | `EditorPageTurn` | 6626 | — | Where the page turn in flight is in its life, or [`EditorPageTurn::Idle`]. |
| `WorkspaceWindow` struct | field | `editor_page_anchor_geometry` | `Option<(f32, f32, f32)>` | 6632 | — | The geometry the page history was built against: `(viewport width, viewport height, row |
| `WorkspaceWindow` struct | field | `vertical_caret_column` | `Option<usize>` | 6640 | — | — |
| `WorkspaceWindow` struct | field | `vertical_caret_x` | `Option<f32>` | 6641 | — | — |
| `WorkspaceWindow` struct | field | `caret_reveal_generation` | `u64` | 6642 | — | Cancels the narrow far-offscreen Enter viewport animation when manual navigation takes |
| `WorkspaceWindow` struct | field | `editor_block_layouts` | `Rc<RefCell<Vec<EditorBlockLayout>>>` | 6645 | — | — |
| `WorkspaceWindow` struct | field | `editor_pointer_rows` | `Rc<RefCell<Vec<EditorPointerRowLayout>>>` | 6646 | — | — |
| `WorkspaceWindow` struct | field | `editor_pointer_rows_offset` | `Rc<RefCell<Option<ListOffset>>>` | 6647 | — | Logical list offset at the moment `editor_pointer_rows` was captured. The rows are read o… |
| `WorkspaceWindow` struct | field | `spotlight_results_content_height` | `Rc<Cell<f32>>` | 6652 | — | Intrinsic height of the Spotlight result rows, in CSS pixels, captured from the previous |
| `WorkspaceWindow` struct | field | `ime_document` | `Option<DocumentId>` | 6655 | — | — |
| `WorkspaceWindow` struct | field | `ime_marked_range` | `Option<Range<SourceOffset>>` | 6656 | — | — |
| `WorkspaceWindow` struct | field | `search_input_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 6657 | — | Geometry/drag authority for whichever one-line search field is currently active. Only one |
| `WorkspaceWindow` struct | field | `search_mouse_selection_anchor_utf16` | `Option<usize>` | 6660 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_filter` | `SidebarFilterState` | 6661 | — | The sidebar's name filter. See [`SidebarFilterState`]. |
| `WorkspaceWindow` struct | field | `outline_filter` | `SidebarFilterState` | 6663 | — | The right pane's heading filter, painted in place of the pane's header strip. |
| `WorkspaceWindow` struct | field | `filter_bounds` | `Rc<RefCell<[Option<Bounds<Pixels>>; 2]>>` | 6669 | — | Where each filter's text was painted, for point-to-offset mapping, indexed by |
| `WorkspaceWindow` struct | field | `filter_mouse_selection_anchor_utf16` | `[Option<usize>; 2]` | 6677 | — | The UTF-16 offset a filter's drag-selection is anchored at, while the button is held, |
| `WorkspaceWindow` struct | field | `pending_outline_center` | `bool` | 6680 | — | Set when the outline should centre itself on the heading the caret is in, consumed by |
| `WorkspaceWindow` struct | field | `outline_last_active_row` | `Option<usize>` | 6686 | — | The outline row the pane painted as active on the last frame, so "the active heading chan… |
| `WorkspaceWindow` struct | field | `code_copied` | `Option<CodeCopyConfirmation>` | 6692 | — | The code block whose copy control is showing `COPIED`, if any. |
| `WorkspaceWindow` struct | field | `code_copy_token` | `u64` | 6698 | — | Monotone source of [`CodeCopyConfirmation::token`]. |
| `WorkspaceWindow` struct | field | `find_input_bounds` | `Rc<RefCell<[Option<Bounds<Pixels>>; 2]>>` | 6700 | — | Hit-test geometry for the find bar's two one-line fields, indexed by `find_field_slot`. |
| `WorkspaceWindow` struct | field | `find_mouse_selection_anchor` | `Option<usize>` | 6705 | — | The fixed end of a find-field drag-selection, in bytes into the focused field. |
| `WorkspaceWindow` struct | field | `git_history_list` | `ListState` | 6707 | — | — |
| `WorkspaceWindow` struct | field | `git_changes_list` | `ListState` | 6708 | — | — |
| `WorkspaceWindow` struct | field | `caret_visible` | `bool` | 6709 | — | — |
| `WorkspaceWindow` struct | field | `next_caret_toggle` | `Instant` | 6710 | — | — |
| `WorkspaceWindow` struct | field | `rename_edit` | `Option<RenameEdit>` | 6711 | — | — |
| `WorkspaceWindow` struct | field | `expected_self_rename` | `Option<ExpectedSelfRename>` | 6712 | — | — |
| `WorkspaceWindow` struct | field | `pending_rename_preview` | `Option<PendingRenamePreview>` | 6713 | — | — |
| `WorkspaceWindow` struct | field | `pending_git_rename` | `Option<PendingGitRenameDecision>` | 6714 | — | — |
| `WorkspaceWindow` struct | field | `git_rename_in_flight` | `Option<GitRenameInFlight>` | 6715 | — | — |
| `WorkspaceWindow` struct | field | `mouse_selection_anchor` | `Option<SourceOffset>` | 6716 | — | — |
| `WorkspaceWindow` struct | field | `editor_drag_autoscroll` | `Option<EditorDragAutoscroll>` | 6717 | — | Active drag-selection edge autoscroll, if the pointer is holding at an editor viewport ed… |
| `WorkspaceWindow` struct | field | `editor_drag_autoscroll_generation` | `u64` | 6720 | — | — |
| `WorkspaceWindow` struct | field | `context_menu` | `Option<ContextMenuState>` | 6721 | — | — |
| `WorkspaceWindow` struct | field | `media_session` | `MediaSession` | 6722 | — | The host-owned OS media session, and the transport commands it delivers. |
| `WorkspaceWindow` struct | field | `media_session_events` | `Receiver<MediaSessionEvent>` | 6729 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_generation` | `u64` | 6730 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_pending_key` | `Option<String>` | 6731 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_pending_preview` | `Option<(u64, FileTooltipPreview)>` | 6732 | — | Excerpt for a tooltip whose hover delay has not elapsed yet. |
| `WorkspaceWindow` struct | field | `file_tooltip_overlay` | `Option<FileTooltipOverlay>` | 6739 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_open` | `bool` | 6740 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_query` | `String` | 6741 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_selection_utf16` | `Range<usize>` | 6742 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_selection_reversed` | `bool` | 6743 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_marked_range_utf16` | `Option<Range<usize>>` | 6744 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_focused` | `bool` | 6745 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 6746 | — | — |
| `WorkspaceWindow` struct | field | `activity_rail_plugin_overflow_open` | `bool` | 6747 | — | True while the rail's plugin-overflow popup is open. |
| `WorkspaceWindow` struct | field | `settings_open` | `bool` | 6754 | — | — |
| `WorkspaceWindow` struct | field | `settings_section` | `SettingsSection` | 6755 | — | — |
| `WorkspaceWindow` struct | field | `font_picker` | `Option<FontSettingTarget>` | 6756 | — | — |
| `WorkspaceWindow` struct | field | `available_fonts` | `Vec<String>` | 6757 | — | — |
| `WorkspaceWindow` struct | field | `font_picker_list` | `ListState` | 6758 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_resize_active` | `bool` | 6759 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_resize_hovered` | `bool` | 6760 | — | True while the pointer is inside the sidebar resize grab band. Tracked separately from |
| `WorkspaceWindow` struct | field | `right_pane_resize_active` | `bool` | 6764 | — | True while the right pane's resize band owns the pointer gesture. |
| `WorkspaceWindow` struct | field | `right_pane_resize_hovered` | `bool` | 6766 | — | See `sidebar_resize_hovered`: the resize cursor must appear on hover as well as mid-drag,… |
| `WorkspaceWindow` struct | field | `right_pane_resize_origin` | `Option<(f32, f32)>` | 6769 | — | `(pointer_x, width)` in logical pixels, captured when the pane drag started. |
| `WorkspaceWindow` struct | field | `outline_list` | `ListState` | 6775 | — | Virtual list backing the right pane's outline. |
| `WorkspaceWindow` struct | field | `outline_list_offsets` | `Vec<usize>` | 6781 | — | Heading offsets currently spliced into `outline_list`, so a re-render can splice only the |
| `WorkspaceWindow` struct | field | `scrollbar_drag` | `Option<ScrollbarDrag>` | 6784 | — | — |
| `WorkspaceWindow` struct | field | `scroll_to_top_generation` | `u64` | 6785 | — | — |
| `WorkspaceWindow` struct | field | `editor_scroll_tween_generation` | `u64` | 6786 | — | Supersedes an in-flight editor scroll tween. |
| `WorkspaceWindow` struct | field | `editor_scroll_tween_request` | `Option<EditorScrollRequest>` | 6792 | — | A source line the next `tick` should animate to, and whether it belongs in the middle of… |
| `WorkspaceWindow` struct | field | `pending_tab_close` | `HashMap<DocumentId, Vec<TabId>>` | 6799 | — | — |
| `WorkspaceWindow` struct | field | `pending_file_operation` | `Option<PendingFileOperation>` | 6800 | — | — |
| `WorkspaceWindow` struct | field | `pending_vault_switch` | `Option<PendingVaultSwitch>` | 6801 | — | — |
| `WorkspaceWindow` struct | field | `external_workspace` | `Option<ExternalWorkspaceSession>` | 6802 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_exports` | `HashSet<DocumentId>` | 6803 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_save_targets` | `HashMap<DocumentId, std::path::PathBuf>` | 6804 | — | — |
| `WorkspaceWindow` struct | field | `external_close_prompt` | `Option<ExternalClosePrompt>` | 6805 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_remove_after_save` | `HashMap<DocumentId, VaultRelativePath>` | 6806 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_discard_after_save` | `HashMap<DocumentId, VaultRelativePath>` | 6807 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_remove_after_export` | `Option<VaultRelativePath>` | 6808 | — | — |
| `WorkspaceWindow` struct | field | `external_existence_checked_at` | `Option<Instant>` | 6809 | — | When the mirror statuses were last re-checked for *existence* only. The check is a `stat`… |
| `WorkspaceWindow` struct | field | `session_dirty_since` | `Option<Instant>` | 6813 | — | — |
| `WorkspaceWindow` struct | field | `last_live_view_state_capture` | `Option<Instant>` | 6814 | — | — |
| `WorkspaceWindow` struct | field | `last_persisted_session` | `VaultSession` | 6815 | — | — |
| `WorkspaceWindow` struct | field | `session_write_thread` | `Option<thread::JoinHandle<(VaultSession, Result<(), String>)>>` | 6816 | — | — |
| `WorkspaceWindow` struct | field | `decorations_dirty_since` | `Option<Instant>` | 6817 | — | — |
| `WorkspaceWindow` struct | field | `last_persisted_decorations` | `VaultDecorations` | 6818 | — | — |
| `WorkspaceWindow` struct | field | `decorations_write_thread` | `Option<thread::JoinHandle<(VaultDecorations, Result<(), String>)>>` | 6819 | — | — |
| `WorkspaceWindow` struct | field | `_theme_appearance_subscription` | `gpui::Subscription` | 6820 | — | — |
| `WorkspaceWindow` struct | field | `_window_activation_subscription` | `gpui::Subscription` | 6821 | — | Re-checks the open document against disk whenever this window becomes active. The vault |
| `LinkDestination` enum | variant | `External` | `(String)` | 6832 | — | A destination the operating system's link handler opens. |
| `LinkDestination` enum | variant | `Vault` | `(VaultRelativePath, String)` | 6834 | — | A vault note, resolved against the tree the way a wikilink is. |
| `RenameWordClass` enum | variant | `Word` | — | 38474 | — | — |
| `RenameWordClass` enum | variant | `Space` | — | 38475 | — | — |
| `RenameWordClass` enum | variant | `Punctuation` | — | 38476 | — | — |
| `EditorScrollbarFrameUnits` struct | field | `total_units` | `f32` | 38959 | — | Whole-document source-line units, from the stable source-unit estimate. |
| `EditorScrollbarFrameUnits` struct | field | `visible_units` | `f32` | 38961 | — | Visible source-line units, always from the stable estimate — see `editor_scrollbar_frame_… |
| `EditorScrollbarFrameUnits` struct | field | `top_units` | `f32` | 38963 | — | Source-line position of the viewport top, from the measured rows when a capture exists. |
| `EditorScrollbarFrameUnits` struct | field | `at_real_bottom` | `bool` | 38965 | — | Whether the document end is genuinely on screen in this frame. |
| `EditorPositionAuthority` enum | variant | `Measured` | — | 38976 | — | The measured rows captured by the previous completed prepaint. |
| `EditorPositionAuthority` enum | variant | `Stable` | — | 38982 | — | The stable source-unit estimate, i.e. the position the app itself last named. |
| `PageSim` struct | field | `heights` | `Vec<f32>` | 39609 | — | — |
| `PageSim` struct | field | `viewport_top` | `f32` | 39610 | — | — |
| `PageSim` struct | field | `viewport_height` | `f32` | 39611 | — | — |
| `PageSim` struct | field | `overlap` | `f32` | 39612 | — | — |

<a id="f0-mods"></a>

### Modules

#### `tests` (test module) — lines 39556–41326 · 1771 lines · 69 items

cfg(test)

| Lines | Len | Kind | Name | Cx | Doc / notes |
| --- | ---: | --- | --- | ---: | --- |
| 39558–39558 | 1 | use | `super::*` | — | — |
| 39560–39573 | 14 | fn | `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` | 1 | test · The find counter reads as a sentence, and it never names a hit the match set does not have. |
| 39575–39599 | 25 | fn | `a_page_step_is_one_viewport_less_the_overlap` | 2 | test · A page turn is one viewport less the overlap, and the overlap is the same distance on every |
| 39601–39613 | 13 | struct | `PageSim` | — | A stand-in for the virtual list: fixed-height blocks, and the item boxes the list would paint |
| 39615–39674 | 60 | impl | `impl PageSim` | — | — |
| 39676–39685 | 10 | fn | `page_sim` | 1 | — |
| 39687–39697 | 11 | fn | `page_frame_lags` | 1 | How far behind the reader the frame a turn measures against can be, in pixels. |
| 39699–39753 | 55 | fn | `five_pages_down_and_five_pages_back_return_to_the_origin` | 5 | test · Five page downs move the viewport by exactly five steps, and five page ups return to the |
| 39755–39783 | 29 | fn | `every_page_keeps_the_same_overlap` | 3 | test · The overlap is a real distance on every page: the previous screen's bottom always ends up |
| 39785–39829 | 45 | fn | `a_page_step_is_the_same_distance_however_old_the_frame_is` | 3 | test · A page step names the same content position however old the frame it was measured against. |
| 39831–39872 | 42 | fn | `a_page_target_lands_inside_the_block_that_contains_it` | 1 | test · The page target is named as the painted block that *contains* the target y plus the pixel |
| 39874–39886 | 13 | fn | `two_page_offsets_are_the_same_only_within_a_sub_pixel` | 1 | test · Two offsets name the same position only within the sub-pixel slack a layout round trip can |
| 39888–39909 | 22 | fn | `animated_page_turn` | 2 | The content positions one animated turn passes through, ending on the landing. |
| 39911–39920 | 10 | fn | `page_frame_steps` | 2 | The distance each frame of a turn moved, the first measured from the reader's own position. |
| 39922–39974 | 53 | fn | `assert_page_turn_is_one_motion` | 3 | Assert the three things a page turn has to be, from one place so both directions are held to |
| 39976–40021 | 46 | fn | `a_page_turn_animates_as_one_decelerating_motion_in_both_directions` | 3 | test · A page turn animates as one motion: it starts on the reader, ends on the landing, and slows |
| 40023–40064 | 42 | fn | `the_old_line_interpolation_slips_after_the_animation_ends` | 3 | test · The mechanism this replaced, kept as a test that fails if the fix is undone. |
| 40066–40112 | 47 | fn | `a_page_up_animates_from_the_reader_onto_the_remembered_position` | 4 | test · A page down and the page up that undoes it are inverses, animation included. |
| 40114–40179 | 66 | fn | `find_bar_columns_leave_a_usable_field_width_on_both_rows` | 2 | test · The find bar's two rows walk one column template, so the field -- the only flexible column -- |
| 40181–40224 | 44 | fn | `a_match_is_split_into_one_segment_per_visual_row` | 1 | test · A match that soft-wraps is one outline per visual row, and the row split follows the same |
| 40226–40261 | 36 | fn | `find_regex_shaded_ranges_cover_the_metacharacters_and_honour_an_escape` | 2 | test · The pattern's syntax is shaded one character at a time, and an escape protects what follows. |
| 40263–40297 | 35 | fn | `a_rows_visible_text_never_contains_a_line_ending` | 3 | test · A row's visible text never contains a line ending, which is what lets `range_row_rects` treat |
| 40299–40352 | 54 | fn | `a_replacement_is_summarised_in_characters` | 1 | test · The strip reports a replacement in characters, on both sides of the edit, and only a batch |
| 40354–40365 | 12 | fn | `rename_edit` | 1 | — |
| 40367–40373 | 7 | fn | `plain_editor_paste_preserves_blank_lines_and_only_normalizes_line_endings` | 1 | test |
| 40375–40381 | 7 | fn | `rename_normalization_trims_only_outer_unicode_whitespace` | 1 | test |
| 40383–40398 | 16 | fn | `rename_selection_replacement_is_utf8_safe_and_collapses_to_new_caret` | 1 | test |
| 40400–40427 | 28 | fn | `spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited_word` | 1 | test |
| 40429–40443 | 15 | fn | `spellcheck_rebase_drops_ranges_crossed_by_deletion` | 1 | test |
| 40445–40449 | 5 | fn | `external_save_suggestion_is_cross_platform_safe` | 1 | test |
| 40451–40459 | 9 | fn | `rename_delete_selection_handles_reverse_selection` | 1 | test |
| 40461–40479 | 19 | fn | `platform_utf16_boundary_adapter_only_repairs_surrogate_split` | 1 | test |
| 40481–40498 | 18 | fn | `selected_character_count_is_utf8_safe_and_normalizes_reverse_selection` | 1 | test |
| 40500–40527 | 28 | fn | `activity_rail_order_keeps_sections_local_and_new_items_stable` | 1 | test |
| 40529–40556 | 28 | fn | `activity_rail_order_retains_hidden_plugin_position_during_visible_reorder` | 1 | test |
| 40558–40563 | 6 | fn | `minimap_wheel_accelerates_and_preserves_native_scroll_direction` | 1 | test |
| 40565–40627 | 63 | fn | `read_aloud_highlight_follows_the_plan_and_an_explicitly_accepted_stale_revision` | 1 | test · Iteration 47: answering "Keep Old Text" to the edit-continuity prompt used to stop the |
| 40629–40643 | 15 | fn | `live_temporary_edits_override_a_persisted_synced_status` | 1 | test |
| 40645–40651 | 7 | fn | `document_scrollbar_progress_uses_stable_whole_document_units` | 1 | test |
| 40653–40669 | 17 | fn | `the_visible_source_lines_account_for_wrapping` | 1 | test · Iteration 65: the thumb's extent is measured in the source lines a viewport really shows, not |
| 40671–40736 | 66 | fn | `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` | 8 | test · Iteration 63 correction: the thumb's progress and a drag's target are the two directions of |
| 40738–40748 | 11 | fn | `a_stable_block_height_is_at_least_one_row` | 1 | test · The block height is one definition, and it never collapses to zero — a zero height would divide |
| 40750–40802 | 53 | fn | `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture` | 3 | test · Iteration 47: a wheel gesture must never make the scrollbar thumb or the minimap marker |
| 40804–40854 | 51 | fn | `editor_scrollbar_frame_units_withhold_a_stale_document_end_claim` | 3 | test · Iteration 47: the measured capture supplies the position, but only a capture taken at the |
| 40856–40918 | 63 | fn | `a_hand_drag_names_its_own_position_and_keeps_the_end_claim` | 2 | test · Iteration 63 second correction: while a **hand** owns the editor's scroll, the position is the |
| 40920–40966 | 47 | fn | `a_block_is_as_tall_as_its_wrapped_lines_paint` | 1 | test · Iteration 63 second correction: a block is as tall as its lines **paint**, so a block whose |
| 40968–40977 | 10 | fn | `pointer_row` | 1 | — |
| 40979–40993 | 15 | fn | `pointer_cell` | 1 | One table cell as the pointer sees it. The layout is an empty one: which cell answers for a |
| 40995–41003 | 9 | fn | `row_bounds` | 1 | — |
| 41005–41038 | 34 | fn | `drag_selection_resolves_the_closest_row_outside_the_painted_band` | 1 | test · Iteration 47: a drag-selection must keep resolving a row once the pointer is pulled past the |
| 41040–41085 | 46 | fn | `a_table_row_answers_with_the_cell_under_the_pointer` | 1 | test · Iteration 63: a rendered Markdown table row has no layout of its own — the table places the |
| 41087–41128 | 42 | fn | `drag_selection_autoscroll_ramps_from_the_viewport_edges` | 1 | test · Iteration 47: autoscroll has to ramp in from the band's inner edge, stay off in the middle of |
| 41130–41135 | 6 | fn | `caret_visibility_scroll_delta_only_moves_after_crossing_viewport_edge` | 1 | test |
| 41137–41141 | 5 | fn | `edit_reveal_never_recenters_a_caret_that_is_already_visible` | 1 | test |
| 41143–41153 | 11 | fn | `platform_text_input_prefers_nonempty_editor_selection_over_collapsed_native_range` | 1 | test |
| 41155–41161 | 7 | fn | `list_prefix_source_positions_map_to_body_visual_column_zero` | 1 | test |
| 41163–41169 | 7 | fn | `rename_double_click_word_range_is_utf8_safe_and_reaches_first_byte` | 1 | test |
| 41171–41179 | 9 | fn | `word_range_utf16_matches_the_rename_segmenter_in_field_offsets` | 1 | test |
| 41181–41189 | 9 | fn | `word_range_utf16_counts_astral_characters_as_surrogate_pairs` | 1 | test |
| 41191–41206 | 16 | fn | `word_range_utf16_stays_inside_the_field_and_on_its_boundaries` | 3 | test |
| 41208–41217 | 10 | fn | `code_block_header_controls_are_owned_only_by_opening_fence` | 1 | test |
| 41219–41226 | 8 | fn | `code_block_copy_range_does_not_skip_source_without_opening_newline` | 1 | test |
| 41228–41247 | 20 | fn | `code_block_rounding_is_stable_when_fence_markers_toggle` | 1 | test |
| 41249–41261 | 13 | fn | `match_centred_window_keeps_the_match_and_spends_the_slack_before_it` | 1 | test |
| 41263–41273 | 11 | fn | `match_centred_window_places_the_match_left_of_centre` | 1 | test |
| 41275–41282 | 8 | fn | `match_centred_window_never_clips_the_front_of_a_long_match` | 1 | test |
| 41284–41289 | 6 | fn | `match_centred_window_clamps_at_the_end_of_the_value` | 1 | test |
| 41291–41300 | 10 | fn | `match_centred_window_refuses_degenerate_inputs` | 1 | test |
| 41302–41325 | 24 | fn | `match_centred_window_is_a_strict_subrange_of_the_value` | 4 | test |

#### `iteration33_table_layout_tests` (test module) — lines 41328–41492 · 165 lines · 9 items

cfg(test)

| Lines | Len | Kind | Name | Cx | Doc / notes |
| --- | ---: | --- | --- | ---: | --- |
| 41330–41330 | 1 | use | `super::*` | — | — |
| 41332–41334 | 3 | fn | `close` | 1 | — |
| 41336–41345 | 10 | fn | `chrome` | 2 | The chrome a cell adds around its text, which is what the width arithmetic has to account |
| 41347–41364 | 18 | fn | `table_row_box_widths_fill_the_readable_column_exactly` | 2 | test |
| 41366–41383 | 18 | fn | `table_row_box_widths_never_squeeze_text_below_min_content` | 3 | test |
| 41385–41408 | 24 | fn | `table_row_box_widths_keep_the_columns_in_proportion` | 1 | test |
| 41410–41430 | 21 | fn | `table_row_box_widths_degrade_honestly_when_nothing_fits` | 1 | test |
| 41432–41456 | 25 | fn | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` | 1 | test |
| 41458–41491 | 34 | fn | `table_column_metrics_are_cached_per_table_and_typography` | 1 | test |

#### `iteration27_rename_tests` (test module) — lines 41494–41947 · 454 lines · 23 items

cfg(test)

| Lines | Len | Kind | Name | Cx | Doc / notes |
| --- | ---: | --- | --- | ---: | --- |
| 41496–41496 | 1 | use | `super::*` | — | — |
| 41497–41497 | 1 | use | `inkvault_core::vault::model::FileObservation` | — | — |
| 41499–41506 | 8 | fn | `long_tree_rename_scroll_keeps_caret_inside_viewport` | 1 | test |
| 41508–41523 | 16 | fn | `inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_row` | 1 | test · The inline title reuses the tree's rename geometry, but unlike the tree it has no persisted |
| 41525–41543 | 19 | fn | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` | 1 | test · The "line being spoken" heuristic, end to end on the pure parts: a fraction of the audio |
| 41545–41563 | 19 | fn | `paused_read_aloud_position_is_frozen_at_the_pause` | 1 | test · Pausing must freeze the in-chunk position rather than let it keep growing with wall time. |
| 41565–41587 | 23 | fn | `a_wrap_boundary_byte_opens_the_row_below_it` | 1 | test · The band's row is the row the character is *painted* on, and a wrap boundary byte is painted |
| 41589–41600 | 12 | fn | `spoken_estimate_ignores_the_markup_the_synthesizer_never_sees` | 1 | test · The estimate is a *point* now, and it is a point in the **spoken** text. A chunk whose source |
| 41602–41624 | 23 | fn | `a_scaled_length_carries_the_same_factor_as_the_text_it_holds` | 3 | test · A length that has to hold a line of text must carry the same factor that text carries. |
| 41626–41637 | 12 | fn | `a_scaled_length_is_its_nominal_value_at_the_reference_font_size` | 1 | test · The reference interface font size is the setting the dialog's constants were tuned at, so a scaled |
| 41639–41658 | 20 | fn | `a_scaled_length_grows_with_the_font_size_and_the_zoom` | 1 | test · It tracks both controls: the font size through its own clamped scale, the zoom multiplicatively. |
| 41660–41663 | 4 | fn | `short_inline_title_name_never_scrolls` | 1 | test |
| 41665–41693 | 29 | fn | `a_rename_lane_prefers_its_measured_width_over_its_estimate` | 1 | test · A rename lane uses the width it actually painted, and only falls back while no frame has |
| 41695–41711 | 17 | fn | `an_over_estimated_lane_is_what_left_the_caret_off_the_edge` | 1 | test · The measured lane and the estimate disagree in exactly the direction the report described: |
| 41713–41743 | 31 | fn | `a_selection_highlight_falls_in_one_half_of_the_caret_split` | 1 | test · A single-line field's selection highlight falls in exactly one half of the caret split, and |
| 41745–41778 | 34 | fn | `a_tab_ground_is_the_theme_surface_until_a_label_tints_it` | 1 | test · An unlabelled tab is the theme's own surface, byte for byte; a labelled one is a *gentle* |
| 41780–41802 | 23 | fn | `editor_fullscreen_remembers_whether_read_aloud_was_visible` | 1 | test · Editor fullscreen must hide the Read Aloud palette and bring it back only when it was on |
| 41804–41814 | 11 | fn | `rename_target_preserves_file_extension_but_not_folder_suffixes` | 1 | test |
| 41816–41838 | 23 | fn | `watcher_echo_is_only_recognized_for_matching_delete_create_pair` | 1 | test |
| 41840–41885 | 46 | fn | `same_numeric_tree_version_does_not_reuse_projection_for_a_new_snapshot` | 1 | test |
| 41887–41898 | 12 | fn | `a_flat_preview_collapses_line_breaks_to_single_spaces` | 1 | test · The two-line flat row's preview is one line: line breaks become single spaces, and a run of |
| 41900–41925 | 26 | fn | `a_flat_preview_is_capped_at_128_characters_and_marks_the_cut` | 1 | test · The preview is capped by *characters*, and a cut always shows as a trailing ellipsis. |
| 41927–41946 | 20 | fn | `a_flat_preview_window_is_clamped_to_the_rows_it_has` | 1 | test · The warm preview window is anchored on the scroll top and clamped to the row count at both |

<a id="f0-consts"></a>

### Constants, statics, type aliases

| Lines | Vis | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- | --- |
| 153–153 | — | const | `EVENT_PUMP` | `const EVENT_PUMP: Duration` | — |
| 154–154 | — | const | `AUTOSAVE_DELAY` | `const AUTOSAVE_DELAY: Duration` | — |
| 155–155 | — | const | `SEARCH_DELAY` | `const SEARCH_DELAY: Duration` | — |
| 156–156 | — | const | `SPOTLIGHT_CONTENT_DELAY` | `const SPOTLIGHT_CONTENT_DELAY: Duration` | — |
| 157–157 | — | const | `CARET_BLINK` | `const CARET_BLINK: Duration` | — |
| 162–162 | — | const | `CARET_REVEAL_PRECISE_FRAMES` | `const CARET_REVEAL_PRECISE_FRAMES: u8` | — |
| 163–163 | — | const | `CARET_ENTER_SCROLL_FRAMES` | `const CARET_ENTER_SCROLL_FRAMES: u8` | — |
| 164–164 | — | const | `CARET_ENTER_SCROLL_FRAME` | `const CARET_ENTER_SCROLL_FRAME: Duration` | — |
| 165–165 | — | const | `SESSION_WRITE_DELAY` | `const SESSION_WRITE_DELAY: Duration` | — |
| 166–166 | — | const | `LIVE_VIEW_STATE_CAPTURE_INTERVAL` | `const LIVE_VIEW_STATE_CAPTURE_INTERVAL: Duration` | — |
| 167–167 | — | const | `SIDEBAR_VIEW_STATE_CAPTURE_INTERVAL` | `const SIDEBAR_VIEW_STATE_CAPTURE_INTERVAL: Duration` | — |
| 168–168 | — | const | `INDEX_HEALTH_RECHECK_DELAY` | `const INDEX_HEALTH_RECHECK_DELAY: Duration` | — |
| 174–174 | — | const | `EXTERNAL_EXISTENCE_POLL_INTERVAL` | `const EXTERNAL_EXISTENCE_POLL_INTERVAL: Duration` | — |
| 179–179 | — | const | `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` | `const EXTERNAL_EXISTENCE_ACTIVATION_FLOOR: Duration` | — |
| 180–180 | — | const | `SCROLLBAR_INSET` | `const SCROLLBAR_INSET: f32` | — |
| 181–181 | — | const | `SCROLLBAR_WIDTH` | `const SCROLLBAR_WIDTH: f32` | — |
| 182–182 | — | const | `SCROLLBAR_MIN_THUMB` | `const SCROLLBAR_MIN_THUMB: f32` | — |
| 189–189 | — | const | `SIDEBAR_RESIZE_GRAB_WIDTH` | `const SIDEBAR_RESIZE_GRAB_WIDTH: f32` | — |
| 190–190 | — | const | `SIDEBAR_RESIZE_GRAB_OUTSIDE` | `const SIDEBAR_RESIZE_GRAB_OUTSIDE: f32` | — |
| 191–191 | — | const | `SIDEBAR_RESIZE_GRAB_GROUP` | `const SIDEBAR_RESIZE_GRAB_GROUP: &str` | — |
| 193–204 | — | const | `SIDEBAR_FILTER_HEIGHT` | `const SIDEBAR_FILTER_HEIGHT: f32` | The sidebar name filter's row height and field height. |
| 205–205 | — | const | `SIDEBAR_FILTER_INPUT_HEIGHT` | `const SIDEBAR_FILTER_INPUT_HEIGHT: f32` | — |
| 206–212 | — | const | `SIDEBAR_FILTER_CLEAR_SIZE` | `const SIDEBAR_FILTER_CLEAR_SIZE: f32` | The clear control's box, and the room the field keeps for it. |
| 213–213 | — | const | `SIDEBAR_FILTER_CLEAR_INSET` | `const SIDEBAR_FILTER_CLEAR_INSET: f32` | — |
| 214–215 | — | const | `SIDEBAR_FILTER_CLEAR_RESERVE` | `const SIDEBAR_FILTER_CLEAR_RESERVE: f32` | — |
| 217–224 | — | const | `FLAT_ROW_PREVIEW_MAX_CHARS` | `const FLAT_ROW_PREVIEW_MAX_CHARS: usize` | Character ceiling on a two-line flat row's text preview. |
| 226–231 | — | const | `FLAT_PREVIEW_WINDOW_BACK` | `const FLAT_PREVIEW_WINDOW_BACK: usize` | How far above the flat list's scroll top the warm preview window reaches. |
| 233–238 | — | const | `FLAT_PREVIEW_WINDOW_AHEAD` | `const FLAT_PREVIEW_WINDOW_AHEAD: usize` | How far below the flat list's scroll top the warm preview window reaches. |
| 240–245 | — | const | `FLAT_PREVIEW_CACHE_MAX` | `const FLAT_PREVIEW_CACHE_MAX: usize` | Upper bound on the preview cache, in rows. |
| 247–248 | — | const | `FLAT_TWO_LINE_LINE_HEIGHT` | `const FLAT_TWO_LINE_LINE_HEIGHT: f32` | Height of each of a two-line flat row's two text lines. |
| 250–252 | — | const | `FLAT_TWO_LINE_PREVIEW_SCALE` | `const FLAT_TWO_LINE_PREVIEW_SCALE: f32` | The preview line's text is a touch smaller than the name above it, as the sidebar's searc… |
| 254–254 | — | const | `INLINE_TITLE_FONT_SCALE` | `const INLINE_TITLE_FONT_SCALE: f32` | — |
| 255–255 | — | const | `INLINE_TITLE_ROW_HEIGHT` | `const INLINE_TITLE_ROW_HEIGHT: f32` | — |
| 256–258 | — | const | `INLINE_TITLE_BOTTOM_PADDING` | `const INLINE_TITLE_BOTTOM_PADDING: f32` | Vertical padding the inline title reserves under its single text line. Kept as a constant… |
| 259–259 | — | const | `TREE_DRAG_THRESHOLD_PX` | `const TREE_DRAG_THRESHOLD_PX: f32` | — |
| 260–260 | — | const | `ACTIVITY_RAIL_DRAG_THRESHOLD_PX` | `const ACTIVITY_RAIL_DRAG_THRESHOLD_PX: f32` | — |
| 261–267 | — | const | `ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER` | `const ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER: [&str; 5]` | — |
| 268–268 | — | const | `EDITOR_TOOLBAR_HORIZONTAL_PADDING` | `const EDITOR_TOOLBAR_HORIZONTAL_PADDING: f32` | — |
| 269–276 | — | const | `TOPBAR_CONTROL_WIDTH` | `const TOPBAR_CONTROL_WIDTH: f32` | The box one control in the top command bar occupies, and the glyph inside it. |
| 277–277 | — | const | `TOPBAR_CONTROL_HEIGHT` | `const TOPBAR_CONTROL_HEIGHT: f32` | — |
| 278–278 | — | const | `TOPBAR_ICON_SIZE` | `const TOPBAR_ICON_SIZE: f32` | — |
| 279–279 | — | const | `EDITOR_TOOLBAR_CONTROL_GAP` | `const EDITOR_TOOLBAR_CONTROL_GAP: f32` | — |
| 280–287 | — | const | `NORMAL_TOPBAR_HEIGHT` | `const NORMAL_TOPBAR_HEIGHT: f32` | The top command bar's height, and therefore the y a popup anchored under it starts at. |
| 288–295 | — | const | `WINDOWS_CAPTION_BUTTON_WIDTH` | `const WINDOWS_CAPTION_BUTTON_WIDTH: f32` | Width of one Windows caption button. |
| 296–302 | — | const | `WINDOWS_FLOATING_CAPTION_HEIGHT` | `const WINDOWS_FLOATING_CAPTION_HEIGHT: f32` | Height given to the caption where a window has no topbar of its own to hang it from. |
| 415–415 | — | const | `TABBAR_HEIGHT` | `const TABBAR_HEIGHT: f32` | — |
| 417–422 | — | const | `STATUS_BAR_HEIGHT` | `const STATUS_BAR_HEIGHT: f32` | Height of the full-width bottom bar that carries the mode rail and the file readouts. |
| 424–429 | — | const | `RAIL_BUTTON_SIZE` | `const RAIL_BUTTON_SIZE: f32` | The mode rail is horizontal, inside the bottom bar: one row of controls reading left to r… |
| 430–430 | — | const | `RAIL_ICON_SIZE` | `const RAIL_ICON_SIZE: f32` | — |
| 431–431 | — | const | `RAIL_ITEM_GAP` | `const RAIL_ITEM_GAP: f32` | — |
| 432–432 | — | const | `RAIL_HORIZONTAL_PADDING` | `const RAIL_HORIZONTAL_PADDING: f32` | — |
| 434–439 | — | const | `RAIL_SECTION_DIVIDER_WIDTH` | `const RAIL_SECTION_DIVIDER_WIDTH: f32` | The rule between the system modes and the plugin commands. |
| 440–440 | — | const | `RAIL_SECTION_DIVIDER_HEIGHT` | `const RAIL_SECTION_DIVIDER_HEIGHT: f32` | — |
| 441–441 | — | const | `RAIL_SECTION_DIVIDER_ALPHA` | `const RAIL_SECTION_DIVIDER_ALPHA: f32` | — |
| 443–456 | — | const | `MAX_ACTIVITY_RAIL_PLUGIN_MODES` | `const MAX_ACTIVITY_RAIL_PLUGIN_MODES: usize` | How many plugin-contributed mode entries the rail will carry, and how many of them sit in… |
| 457–457 | — | const | `ACTIVITY_RAIL_INLINE_PLUGIN_MODES` | `const ACTIVITY_RAIL_INLINE_PLUGIN_MODES: usize` | — |
| 459–464 | — | const | `ACTIVITY_RAIL_OVERFLOW_COLUMNS` | `const ACTIVITY_RAIL_OVERFLOW_COLUMNS: usize` | How many overflow entries share a row in the rail's overflow popup. |
| 466–471 | — | type alias | `ActivityRailPluginEntry` | `type ActivityRailPluginEntry = (String, String, String)` | One plugin-contributed rail entry: `(persisted key, plugin id, command id)`. |
| 508–513 | — | const | `TOP_CHROME_COLLAPSED_WIDTH` | `const TOP_CHROME_COLLAPSED_WIDTH: f32` | Width of the topbar's left chrome while the sidebar is collapsed. |
| 515–521 | — | const | `SEARCH_MIN_INDEXED_QUERY_CHARS` | `const SEARCH_MIN_INDEXED_QUERY_CHARS: usize` | The shortest query the indexed search is asked to answer. |
| 522–522 | — | const | `GIT_HISTORY_POPUP_GAP` | `const GIT_HISTORY_POPUP_GAP: f32` | — |
| 523–523 | — | const | `EDITOR_SCROLL_FALLBACK_ROW_HEIGHT` | `const EDITOR_SCROLL_FALLBACK_ROW_HEIGHT: f32` | — |
| 528–528 | — | const | `EDITOR_DRAG_AUTOSCROLL_BAND` | `const EDITOR_DRAG_AUTOSCROLL_BAND: f32` | — |
| 529–529 | — | const | `EDITOR_DRAG_AUTOSCROLL_MAX_STEP` | `const EDITOR_DRAG_AUTOSCROLL_MAX_STEP: f32` | — |
| 530–530 | — | const | `EDITOR_DRAG_AUTOSCROLL_TICK` | `const EDITOR_DRAG_AUTOSCROLL_TICK: Duration` | — |
| 534–534 | — | const | `EDITOR_LIST_OVERDRAW_PX` | `const EDITOR_LIST_OVERDRAW_PX: f32` | — |
| 538–538 | — | const | `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | `const EDITOR_PREPARED_BLOCK_CACHE_LIMIT: usize` | — |
| 539–539 | — | const | `EDITOR_SHAPED_LINE_CACHE_LIMIT` | `const EDITOR_SHAPED_LINE_CACHE_LIMIT: usize` | — |
| 540–540 | — | const | `EDITOR_NUMBER_SHAPE_CACHE_LIMIT` | `const EDITOR_NUMBER_SHAPE_CACHE_LIMIT: usize` | — |
| 541–543 | — | const | `EDITOR_TABLE_METRICS_CACHE_LIMIT` | `const EDITOR_TABLE_METRICS_CACHE_LIMIT: usize` | How many tables keep their measured column widths between frames. Entries are tiny and a… |
| 544–545 | — | const | `TABLE_CELL_PADDING_X` | `const TABLE_CELL_PADDING_X: f32` | Horizontal padding inside a rendered table cell, in logical pixels at 100% zoom. |
| 546–547 | — | const | `TABLE_CELL_RULE_WIDTH` | `const TABLE_CELL_RULE_WIDTH: f32` | Width of the vertical rule drawn between two rendered table cells, in logical pixels. |
| 548–549 | — | const | `TABLE_ROW_EDGE_WIDTH` | `const TABLE_ROW_EDGE_WIDTH: f32` | Width of the border a table row draws along its own left and right edge, in logical pixel… |
| 550–550 | — | const | `TRANSFORM_PREVIEW_OVERDRAW_PX` | `const TRANSFORM_PREVIEW_OVERDRAW_PX: f32` | — |
| 551–551 | — | const | `GIT_STATUS_DELAY` | `const GIT_STATUS_DELAY: Duration` | — |
| 552–552 | — | const | `GIT_CHANGES_REFRESH_INTERVAL` | `const GIT_CHANGES_REFRESH_INTERVAL: Duration` | — |
| 553–553 | — | const | `GIT_HISTORY_LIMIT` | `const GIT_HISTORY_LIMIT: usize` | — |
| 554–554 | — | const | `MINIMAP_UPDATE_DELAY` | `const MINIMAP_UPDATE_DELAY: Duration` | — |
| 555–555 | — | const | `MINIMAP_RETRY_DELAY` | `const MINIMAP_RETRY_DELAY: Duration` | — |
| 556–556 | — | const | `MINIMAP_AUTO_LINE_THRESHOLD` | `const MINIMAP_AUTO_LINE_THRESHOLD: u32` | — |
| 557–557 | — | const | `MINIMAP_WHEEL_LINE_PX` | `const MINIMAP_WHEEL_LINE_PX: f32` | — |
| 558–558 | — | const | `MINIMAP_WHEEL_SCROLL_MULTIPLIER` | `const MINIMAP_WHEEL_SCROLL_MULTIPLIER: f32` | — |
| 559–559 | — | const | `MINIMAP_DRAG_THRESHOLD_PX` | `const MINIMAP_DRAG_THRESHOLD_PX: f32` | — |
| 560–560 | — | const | `SCROLL_TO_TOP_FRAMES` | `const SCROLL_TO_TOP_FRAMES: u8` | — |
| 561–561 | — | const | `SCROLL_TO_TOP_FRAME` | `const SCROLL_TO_TOP_FRAME: Duration` | — |
| 562–571 | — | const | `EDITOR_SCROLL_TWEEN_FRAMES` | `const EDITOR_SCROLL_TWEEN_FRAMES: u8` | An in-document scroll tween. Nine frames of 14 ms is about 126 ms: long enough that the e… |
| 572–572 | — | const | `EDITOR_SCROLL_TWEEN_FRAME` | `const EDITOR_SCROLL_TWEEN_FRAME: Duration` | — |
| 573–587 | — | const | `PAGE_SCROLL_OVERLAP_LINES` | `const PAGE_SCROLL_OVERLAP_LINES: f32` | How much of the previous screen a page turn leaves behind, in **lines of body text**. |
| 588–590 | — | const | `PAGE_SCROLL_HISTORY_LIMIT` | `const PAGE_SCROLL_HISTORY_LIMIT: usize` | How many page positions the history keeps. A reader walks forward and back over a handful… |
| 591–591 | — | const | `BASE_REM_SIZE` | `const BASE_REM_SIZE: f32` | — |
| 592–592 | — | const | `UI_ZOOM_STEP` | `const UI_ZOOM_STEP: f32` | — |
| 593–594 | — | const | `EDITOR_FONT_SIZE_STEP` | `const EDITOR_FONT_SIZE_STEP: f32` | One press of `Cmd+=` / `Cmd+-` while the note text owns the keyboard. |
| 595–597 | — | const | `EDITOR_FONT_SIZE_MIN` | `const EDITOR_FONT_SIZE_MIN: f32` | Bounds shared with the Settings window's editor-font control so the shortcut and the cont… |
| 598–598 | — | const | `EDITOR_FONT_SIZE_MAX` | `const EDITOR_FONT_SIZE_MAX: f32` | — |
| 599–601 | — | const | `FIND_FIELD_FONT_BASE` | `const FIND_FIELD_FONT_BASE: f32` | Base point size of the find bar's one-line fields. Shared by the renderer and the pointer… |
| 603–609 | — | const | `FIND_BAR_STANDARD_WIDTH` | `const FIND_BAR_STANDARD_WIDTH: f32` | The find bar's width when it is not spanning the editor. |
| 610–614 | — | const | `FIND_BAR_MIN_WIDTH` | `const FIND_BAR_MIN_WIDTH: f32` | The narrowest the bar may become. In full width it spans the editor, and on a narrow wind… |
| 615–616 | — | const | `FIND_BAR_EDGE_INSET` | `const FIND_BAR_EDGE_INSET: f32` | How far the full-width bar is inset from the editor's left edge. |
| 617–624 | — | const | `FIND_BAR_WIDEN_STRIP_WIDTH` | `const FIND_BAR_WIDEN_STRIP_WIDTH: f32` | The narrow vertical strip on the bar's left edge that switches its width. |
| 625–629 | — | const | `FIND_BAR_CONTROL_SIZE` | `const FIND_BAR_CONTROL_SIZE: f32` | Size of a square control in the bar's trailing action cluster. |
| 630–631 | — | const | `FIND_BAR_OPTION_SIZE` | `const FIND_BAR_OPTION_SIZE: f32` | Size of an option toggle (`Aa` / `W` / `.*`). |
| 632–638 | — | const | `FIND_BAR_OPTIONS_WIDTH` | `const FIND_BAR_OPTIONS_WIDTH: f32` | The width of the option column. |
| 639–640 | — | const | `FIND_BAR_GAP` | `const FIND_BAR_GAP: f32` | The bar's gap, used both between and inside its rows. |
| 641–643 | — | const | `FIND_BAR_OPTION_GAP` | `const FIND_BAR_OPTION_GAP: f32` | The tighter gap *inside* the option group, so `Aa W .*` reads as one cluster sitting left… |
| 644–648 | — | const | `FIND_BAR_ACTION_WIDTH` | `const FIND_BAR_ACTION_WIDTH: f32` | The width shared by the two text actions (`Find`, `Replace`). |
| 649–650 | — | const | `FIND_BAR_FIELD_COLUMN` | `const FIND_BAR_FIELD_COLUMN: usize` | Which entry of [`FIND_BAR_COLUMNS`] is the flexible text field. |
| 651–673 | — | const | `FIND_BAR_COLUMNS` | `const FIND_BAR_COLUMNS: [f32; 7]` | The find bar's column template, shared by the query row and the replace row. |
| 675–680 | — | const | `FIND_BAR_ALL_WIDTH` | `const FIND_BAR_ALL_WIDTH: f32` | The width of `All`, which spans the query row's last two columns including the gap betwee… |
| 682–687 | — | const | `_` | `const _: ()` | The template's one flexible column has to be the field's. |
| 689–690 | — | const | `FIND_EVENT_TTL` | `const FIND_EVENT_TTL: Duration` | How long a find-local event message replaces the counter before the counter comes back. |
| 692–697 | — | const | `FIND_EVENT_FADE` | `const FIND_EVENT_FADE: Duration` | How long the cross-fade between the counter and an event message takes. |
| 699–704 | — | const | `FIND_COUNT_ALPHA` | `const FIND_COUNT_ALPHA: f32` | The counter block's text alphas. |
| 705–705 | — | const | `FIND_COUNT_EMPTY_ALPHA` | `const FIND_COUNT_EMPTY_ALPHA: f32` | — |
| 706–706 | — | const | `FIND_EVENT_ALPHA` | `const FIND_EVENT_ALPHA: f32` | — |
| 708–715 | — | const | `FIND_REGEX_METACHARACTERS` | `const FIND_REGEX_METACHARACTERS: &[char]` | The characters a regex reads as syntax rather than as text to search for. |
| 717–722 | — | const | `FIND_END_OF_MATCHES_NOTICE` | `const FIND_END_OF_MATCHES_NOTICE: &str` | Shown when a stepper runs into the end of the match set. |
| 723–723 | — | const | `FIND_START_OF_MATCHES_NOTICE` | `const FIND_START_OF_MATCHES_NOTICE: &str` | — |
| 724–730 | — | const | `FIND_COUNT_PENDING_LABEL` | `const FIND_COUNT_PENDING_LABEL: &str` | The counter's reading while the match set does not belong to the note's current revision. |
| 731–733 | — | const | `FIND_NO_MORE_BELOW` | `const FIND_NO_MORE_BELOW: &str` | The same edge, appended to a replacement that did happen. Lower case, because it is the s… |
| 734–734 | — | const | `FIND_NO_MORE_ABOVE` | `const FIND_NO_MORE_ABOVE: &str` | — |
| 736–740 | — | const | `FIND_MATCH_OUTLINE_WIDTH` | `const FIND_MATCH_OUTLINE_WIDTH: f32` | The stroke around a find-bar match in the editor. |
| 741–746 | — | const | `FIND_MATCH_CORNER_RADIUS` | `const FIND_MATCH_CORNER_RADIUS: f32` | The corner radius of a match outline. |
| 748–753 | — | const | `TOOLTIP_PREVIEW_LINE_CHARS` | `const TOOLTIP_PREVIEW_LINE_CHARS: usize` | Characters of a tooltip preview that are assumed to fit on one wrapped line. |
| 972–978 | — | const | `SPINNER_GLYPH_STEP` | `const SPINNER_GLYPH_STEP: Duration` | How long one glyph of the shared `◐◓◑◒` busy indicator stays on screen. |
| 988–988 | — | const | `GLYPHS` | `const GLYPHS: [&str; 4]` | — |
| 1109–1117 | — | const | `TREE_LABEL_OPTIONS` | `const TREE_LABEL_OPTIONS: [TreeLabelColor; 7]` | — |
| 1131–1138 | — | const | `TAB_LABEL_TINT_ALPHA` | `const TAB_LABEL_TINT_ALPHA: f32` | How strongly a tab's colour label tints its ground. |
| 1139–1139 | — | const | `TAB_LABEL_TINT_ALPHA_ACTIVE` | `const TAB_LABEL_TINT_ALPHA_ACTIVE: f32` | — |
| 1309–1309 | — | const | `MAX_RUN` | `const MAX_RUN: usize` | — |
| 2667–2671 | — | const | `CONTEXT_MENU_SPELLING_ROWS` | `const CONTEXT_MENU_SPELLING_ROWS: usize` | How many corrections the editor's right-click menu offers above Cut/Copy/Paste. |
| 2673–2681 | — | const | `CONTEXT_MENU_SPELLING_ROW_IDS` | `const CONTEXT_MENU_SPELLING_ROW_IDS: [&str; CONTEXT_MENU_SPELLING_ROWS]` | Stable element ids for the suggestion rows, indexed by row. |
| 5255–5262 | — | type alias | `SidebarFilterState` | `type SidebarFilterState = FilterField` | The sidebar's name filter and the right pane's heading filter. |
| 6406–6407 | — | const | `CODE_COPY_CONFIRMATION_TTL` | `const CODE_COPY_CONFIRMATION_TTL: Duration` | How long a code block's copy control reads `COPIED` before it goes back to `COPY`. |
| 6409–6414 | — | const | `CODE_COPY_CONTROL_MIN_WIDTH` | `const CODE_COPY_CONTROL_MIN_WIDTH: f32` | The copy control's width, sized for the longer of its two labels. |
| 30128–30128 | — | const | `READ_ALOUD_TIMELINE_BUCKETS` | `const READ_ALOUD_TIMELINE_BUCKETS: usize` | — |
| 40760–40760 | — | const | `STABLE_STEP` | `const STABLE_STEP: f32` | — |
| 40761–40761 | — | const | `MEASURED_STEP` | `const MEASURED_STEP: f32` | — |

<a id="f0-tests"></a>

### Tests

84 test item(s) over 2042 lines (4.9%) in 3 test module(s).

| Test module | Lines | Len | Tests | Items |
| --- | --- | ---: | ---: | ---: |
| `tests` | 39556–41326 | 1771 | 57 | 69 |
| `iteration33_table_layout_tests` | 41328–41492 | 165 | 6 | 9 |
| `iteration27_rename_tests` | 41494–41947 | 454 | 21 | 23 |

| Lines | Len | Module | Test | Flags | Doc |
| --- | ---: | --- | --- | --- | --- |
| 39560–39573 | 14 | `tests` | `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` | — | The find counter reads as a sentence, and it never names a hit the match set does not have. |
| 39575–39599 | 25 | `tests` | `a_page_step_is_one_viewport_less_the_overlap` | — | A page turn is one viewport less the overlap, and the overlap is the same distance on every |
| 39699–39753 | 55 | `tests` | `five_pages_down_and_five_pages_back_return_to_the_origin` | — | Five page downs move the viewport by exactly five steps, and five page ups return to the |
| 39755–39783 | 29 | `tests` | `every_page_keeps_the_same_overlap` | — | The overlap is a real distance on every page: the previous screen's bottom always ends up |
| 39785–39829 | 45 | `tests` | `a_page_step_is_the_same_distance_however_old_the_frame_is` | — | A page step names the same content position however old the frame it was measured against. |
| 39831–39872 | 42 | `tests` | `a_page_target_lands_inside_the_block_that_contains_it` | — | The page target is named as the painted block that *contains* the target y plus the pixel |
| 39874–39886 | 13 | `tests` | `two_page_offsets_are_the_same_only_within_a_sub_pixel` | — | Two offsets name the same position only within the sub-pixel slack a layout round trip can |
| 39976–40021 | 46 | `tests` | `a_page_turn_animates_as_one_decelerating_motion_in_both_directions` | — | A page turn animates as one motion: it starts on the reader, ends on the landing, and slows |
| 40023–40064 | 42 | `tests` | `the_old_line_interpolation_slips_after_the_animation_ends` | — | The mechanism this replaced, kept as a test that fails if the fix is undone. |
| 40066–40112 | 47 | `tests` | `a_page_up_animates_from_the_reader_onto_the_remembered_position` | — | A page down and the page up that undoes it are inverses, animation included. |
| 40114–40179 | 66 | `tests` | `find_bar_columns_leave_a_usable_field_width_on_both_rows` | — | The find bar's two rows walk one column template, so the field -- the only flexible column -- |
| 40181–40224 | 44 | `tests` | `a_match_is_split_into_one_segment_per_visual_row` | — | A match that soft-wraps is one outline per visual row, and the row split follows the same |
| 40226–40261 | 36 | `tests` | `find_regex_shaded_ranges_cover_the_metacharacters_and_honour_an_escape` | — | The pattern's syntax is shaded one character at a time, and an escape protects what follows. |
| 40263–40297 | 35 | `tests` | `a_rows_visible_text_never_contains_a_line_ending` | — | A row's visible text never contains a line ending, which is what lets `range_row_rects` treat |
| 40299–40352 | 54 | `tests` | `a_replacement_is_summarised_in_characters` | — | The strip reports a replacement in characters, on both sides of the edit, and only a batch |
| 40367–40373 | 7 | `tests` | `plain_editor_paste_preserves_blank_lines_and_only_normalizes_line_endings` | — | — |
| 40375–40381 | 7 | `tests` | `rename_normalization_trims_only_outer_unicode_whitespace` | — | — |
| 40383–40398 | 16 | `tests` | `rename_selection_replacement_is_utf8_safe_and_collapses_to_new_caret` | — | — |
| 40400–40427 | 28 | `tests` | `spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited_word` | — | — |
| 40429–40443 | 15 | `tests` | `spellcheck_rebase_drops_ranges_crossed_by_deletion` | — | — |
| 40445–40449 | 5 | `tests` | `external_save_suggestion_is_cross_platform_safe` | — | — |
| 40451–40459 | 9 | `tests` | `rename_delete_selection_handles_reverse_selection` | — | — |
| 40461–40479 | 19 | `tests` | `platform_utf16_boundary_adapter_only_repairs_surrogate_split` | — | — |
| 40481–40498 | 18 | `tests` | `selected_character_count_is_utf8_safe_and_normalizes_reverse_selection` | — | — |
| 40500–40527 | 28 | `tests` | `activity_rail_order_keeps_sections_local_and_new_items_stable` | — | — |
| 40529–40556 | 28 | `tests` | `activity_rail_order_retains_hidden_plugin_position_during_visible_reorder` | — | — |
| 40558–40563 | 6 | `tests` | `minimap_wheel_accelerates_and_preserves_native_scroll_direction` | — | — |
| 40565–40627 | 63 | `tests` | `read_aloud_highlight_follows_the_plan_and_an_explicitly_accepted_stale_revision` | — | Iteration 47: answering "Keep Old Text" to the edit-continuity prompt used to stop the |
| 40629–40643 | 15 | `tests` | `live_temporary_edits_override_a_persisted_synced_status` | — | — |
| 40645–40651 | 7 | `tests` | `document_scrollbar_progress_uses_stable_whole_document_units` | — | — |
| 40653–40669 | 17 | `tests` | `the_visible_source_lines_account_for_wrapping` | — | Iteration 65: the thumb's extent is measured in the source lines a viewport really shows, not |
| 40671–40736 | 66 | `tests` | `a_scrollbar_unit_survives_the_round_trip_through_a_block_offset` | — | Iteration 63 correction: the thumb's progress and a drag's target are the two directions of |
| 40738–40748 | 11 | `tests` | `a_stable_block_height_is_at_least_one_row` | — | The block height is one definition, and it never collapses to zero — a zero height would divide |
| 40750–40802 | 53 | `tests` | `editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture` | — | Iteration 47: a wheel gesture must never make the scrollbar thumb or the minimap marker |
| 40804–40854 | 51 | `tests` | `editor_scrollbar_frame_units_withhold_a_stale_document_end_claim` | — | Iteration 47: the measured capture supplies the position, but only a capture taken at the |
| 40856–40918 | 63 | `tests` | `a_hand_drag_names_its_own_position_and_keeps_the_end_claim` | — | Iteration 63 second correction: while a **hand** owns the editor's scroll, the position is the |
| 40920–40966 | 47 | `tests` | `a_block_is_as_tall_as_its_wrapped_lines_paint` | — | Iteration 63 second correction: a block is as tall as its lines **paint**, so a block whose |
| 41005–41038 | 34 | `tests` | `drag_selection_resolves_the_closest_row_outside_the_painted_band` | — | Iteration 47: a drag-selection must keep resolving a row once the pointer is pulled past the |
| 41040–41085 | 46 | `tests` | `a_table_row_answers_with_the_cell_under_the_pointer` | — | Iteration 63: a rendered Markdown table row has no layout of its own — the table places the |
| 41087–41128 | 42 | `tests` | `drag_selection_autoscroll_ramps_from_the_viewport_edges` | — | Iteration 47: autoscroll has to ramp in from the band's inner edge, stay off in the middle of |
| 41130–41135 | 6 | `tests` | `caret_visibility_scroll_delta_only_moves_after_crossing_viewport_edge` | — | — |
| 41137–41141 | 5 | `tests` | `edit_reveal_never_recenters_a_caret_that_is_already_visible` | — | — |
| 41143–41153 | 11 | `tests` | `platform_text_input_prefers_nonempty_editor_selection_over_collapsed_native_range` | — | — |
| 41155–41161 | 7 | `tests` | `list_prefix_source_positions_map_to_body_visual_column_zero` | — | — |
| 41163–41169 | 7 | `tests` | `rename_double_click_word_range_is_utf8_safe_and_reaches_first_byte` | — | — |
| 41171–41179 | 9 | `tests` | `word_range_utf16_matches_the_rename_segmenter_in_field_offsets` | — | — |
| 41181–41189 | 9 | `tests` | `word_range_utf16_counts_astral_characters_as_surrogate_pairs` | — | — |
| 41191–41206 | 16 | `tests` | `word_range_utf16_stays_inside_the_field_and_on_its_boundaries` | — | — |
| 41208–41217 | 10 | `tests` | `code_block_header_controls_are_owned_only_by_opening_fence` | — | — |
| 41219–41226 | 8 | `tests` | `code_block_copy_range_does_not_skip_source_without_opening_newline` | — | — |
| 41228–41247 | 20 | `tests` | `code_block_rounding_is_stable_when_fence_markers_toggle` | — | — |
| 41249–41261 | 13 | `tests` | `match_centred_window_keeps_the_match_and_spends_the_slack_before_it` | — | — |
| 41263–41273 | 11 | `tests` | `match_centred_window_places_the_match_left_of_centre` | — | — |
| 41275–41282 | 8 | `tests` | `match_centred_window_never_clips_the_front_of_a_long_match` | — | — |
| 41284–41289 | 6 | `tests` | `match_centred_window_clamps_at_the_end_of_the_value` | — | — |
| 41291–41300 | 10 | `tests` | `match_centred_window_refuses_degenerate_inputs` | — | — |
| 41302–41325 | 24 | `tests` | `match_centred_window_is_a_strict_subrange_of_the_value` | — | — |
| 41347–41364 | 18 | `iteration33_table_layout_tests` | `table_row_box_widths_fill_the_readable_column_exactly` | — | — |
| 41366–41383 | 18 | `iteration33_table_layout_tests` | `table_row_box_widths_never_squeeze_text_below_min_content` | — | — |
| 41385–41408 | 24 | `iteration33_table_layout_tests` | `table_row_box_widths_keep_the_columns_in_proportion` | — | — |
| 41410–41430 | 21 | `iteration33_table_layout_tests` | `table_row_box_widths_degrade_honestly_when_nothing_fits` | — | — |
| 41432–41456 | 25 | `iteration33_table_layout_tests` | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` | — | — |
| 41458–41491 | 34 | `iteration33_table_layout_tests` | `table_column_metrics_are_cached_per_table_and_typography` | — | — |
| 41499–41506 | 8 | `iteration27_rename_tests` | `long_tree_rename_scroll_keeps_caret_inside_viewport` | — | — |
| 41508–41523 | 16 | `iteration27_rename_tests` | `inline_title_rename_scroll_keeps_the_caret_inside_the_clipped_row` | — | The inline title reuses the tree's rename geometry, but unlike the tree it has no persisted |
| 41525–41543 | 19 | `iteration27_rename_tests` | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` | — | The "line being spoken" heuristic, end to end on the pure parts: a fraction of the audio |
| 41545–41563 | 19 | `iteration27_rename_tests` | `paused_read_aloud_position_is_frozen_at_the_pause` | — | Pausing must freeze the in-chunk position rather than let it keep growing with wall time. |
| 41565–41587 | 23 | `iteration27_rename_tests` | `a_wrap_boundary_byte_opens_the_row_below_it` | — | The band's row is the row the character is *painted* on, and a wrap boundary byte is painted |
| 41589–41600 | 12 | `iteration27_rename_tests` | `spoken_estimate_ignores_the_markup_the_synthesizer_never_sees` | — | The estimate is a *point* now, and it is a point in the **spoken** text. A chunk whose source |
| 41602–41624 | 23 | `iteration27_rename_tests` | `a_scaled_length_carries_the_same_factor_as_the_text_it_holds` | — | A length that has to hold a line of text must carry the same factor that text carries. |
| 41626–41637 | 12 | `iteration27_rename_tests` | `a_scaled_length_is_its_nominal_value_at_the_reference_font_size` | — | The reference interface font size is the setting the dialog's constants were tuned at, so a scaled |
| 41639–41658 | 20 | `iteration27_rename_tests` | `a_scaled_length_grows_with_the_font_size_and_the_zoom` | — | It tracks both controls: the font size through its own clamped scale, the zoom multiplicatively. |
| 41660–41663 | 4 | `iteration27_rename_tests` | `short_inline_title_name_never_scrolls` | — | — |
| 41665–41693 | 29 | `iteration27_rename_tests` | `a_rename_lane_prefers_its_measured_width_over_its_estimate` | — | A rename lane uses the width it actually painted, and only falls back while no frame has |
| 41695–41711 | 17 | `iteration27_rename_tests` | `an_over_estimated_lane_is_what_left_the_caret_off_the_edge` | — | The measured lane and the estimate disagree in exactly the direction the report described: |
| 41713–41743 | 31 | `iteration27_rename_tests` | `a_selection_highlight_falls_in_one_half_of_the_caret_split` | — | A single-line field's selection highlight falls in exactly one half of the caret split, and |
| 41745–41778 | 34 | `iteration27_rename_tests` | `a_tab_ground_is_the_theme_surface_until_a_label_tints_it` | — | An unlabelled tab is the theme's own surface, byte for byte; a labelled one is a *gentle* |
| 41780–41802 | 23 | `iteration27_rename_tests` | `editor_fullscreen_remembers_whether_read_aloud_was_visible` | — | Editor fullscreen must hide the Read Aloud palette and bring it back only when it was on |
| 41804–41814 | 11 | `iteration27_rename_tests` | `rename_target_preserves_file_extension_but_not_folder_suffixes` | — | — |
| 41816–41838 | 23 | `iteration27_rename_tests` | `watcher_echo_is_only_recognized_for_matching_delete_create_pair` | — | — |
| 41840–41885 | 46 | `iteration27_rename_tests` | `same_numeric_tree_version_does_not_reuse_projection_for_a_new_snapshot` | — | — |
| 41887–41898 | 12 | `iteration27_rename_tests` | `a_flat_preview_collapses_line_breaks_to_single_spaces` | — | The two-line flat row's preview is one line: line breaks become single spaces, and a run of |
| 41900–41925 | 26 | `iteration27_rename_tests` | `a_flat_preview_is_capped_at_128_characters_and_marks_the_cut` | — | The preview is capped by *characters*, and a cut always shows as a trailing ellipsis. |
| 41927–41946 | 20 | `iteration27_rename_tests` | `a_flat_preview_window_is_clamped_to_the_rows_it_has` | — | The warm preview window is anchored on the scroll top and clamped to the row count at both |

<a id="f0-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 37232–38168 | 937 | — | — | 86 | 16 | `render_editor_block` | — |
| 4203–5080 | 878 | — | &self | 37 | 10 | `section_content` | `impl SettingsWindow` |
| 35767–36530 | 764 | — | &mut self | 31 | 7 | `render` | `impl Render for EditorSurface` |
| 32374–33105 | 732 | — | &mut self | 17 | 5 | `render_settings_content` | `impl WorkspaceWindow` |
| 33827–34496 | 670 | — | &mut self | 35 | 8 | `render_context_menu` | `impl WorkspaceWindow` |
| 29958–30599 | 642 | — | &self | 23 | 6 | `render_read_aloud_launch_panel` | `impl WorkspaceWindow` |
| 23562–24084 | 523 | — | &mut self | 28 | 11 | `render_tree` | `impl WorkspaceWindow` |
| 24086–24580 | 495 | — | &mut self | 18 | 10 | `render_flat_files` | `impl WorkspaceWindow` |
| 31286–31768 | 483 | — | &mut self | 41 | 7 | `render_spotlight` | `impl WorkspaceWindow` |
| 29426–29897 | 472 | — | &mut self | 19 | 4 | `render_find_in_file` | `impl WorkspaceWindow` |
| 9654–10108 | 455 | — | &mut self | 58 | 7 | `apply_event` | `impl WorkspaceWindow` |
| 27088–27524 | 437 | — | &mut self | 11 | 8 | `render_global_search` | `impl WorkspaceWindow` |
| 6839–7234 | 396 | pub | — | 16 | 7 | `new` | `impl WorkspaceWindow` |
| 18337–18714 | 378 | — | &mut self | 51 | 8 | `apply_git_result` | `impl WorkspaceWindow` |
| 26083–26432 | 350 | — | &self | 12 | 3 | `render_read_aloud_sidebar` | `impl WorkspaceWindow` |
| 28306–28653 | 348 | — | &mut self | 16 | 9 | `render_git_history_popup` | `impl WorkspaceWindow` |
| 7236–7555 | 320 | — | &mut self | 44 | 4 | `tick` | `impl WorkspaceWindow` |
| 11552–11863 | 312 | — | &mut self | 53 | 5 | `on_key_down` | `impl WorkspaceWindow` |
| 36946–37230 | 285 | — | — | 13 | 9 | `render_inline_title_block` | — |
| 33333–33613 | 281 | — | &mut self | 3 | 4 | `render_transform_preview` | `impl WorkspaceWindow` |
| 19099–19377 | 279 | — | &mut self | 31 | 8 | `apply_save_result` | `impl WorkspaceWindow` |
| 24582–24831 | 250 | — | &mut self | 10 | 8 | `render_git_changes_sidebar` | `impl WorkspaceWindow` |
| 36534–36771 | 238 | — | &mut self | 5 | 3 | `render` | `impl Render for WorkspaceWindow` |
| 10660–10888 | 229 | — | &mut self | 20 | 8 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 27799–28023 | 225 | — | &mut self | 10 | 10 | `render_tabbar` | `impl WorkspaceWindow` |
| 33107–33331 | 225 | — | &mut self | 1 | 3 | `render_plugin_command_picker` | `impl WorkspaceWindow` |
| 2345–2559 | 215 | — | &mut self | 0 | 2 | `render` | `impl Render for LandingWindow` |
| 10408–10619 | 212 | — | &mut self | 33 | 8 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 25040–25227 | 188 | — | &self | 5 | 5 | `render_filter_field` | `impl WorkspaceWindow` |
| 31854–32040 | 187 | — | &mut self | 12 | 5 | `render_vault_switcher` | `impl WorkspaceWindow` |
| 28926–29094 | 169 | — | &mut self | 16 | 6 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 25229–25394 | 166 | — | &mut self | 9 | 8 | `render_sidebar` | `impl WorkspaceWindow` |
| 27526–27684 | 159 | — | &mut self | 10 | 8 | `render_document_breadcrumbs` | `impl WorkspaceWindow` |
| 4046–4201 | 156 | — | &self | 7 | 2 | `theme_controls` | `impl SettingsWindow` |
| 14377–14527 | 151 | — | &mut self | 12 | 5 | `refresh_spotlight_fast` | `impl WorkspaceWindow` |
| 34646–34793 | 148 | — | &self | 3 | 3 | `render_git_rename_prompt` | `impl WorkspaceWindow` |
| 34498–34644 | 147 | — | &self | 3 | 4 | `render_external_close_prompt` | `impl WorkspaceWindow` |
| 20917–21062 | 146 | — | &self | 14 | 4 | `scrollbar_metrics` | `impl WorkspaceWindow` |
| 3601–3744 | 144 | — | &mut self | 3 | 6 | `render_standalone_font_picker` | `impl SettingsWindow` |
| 33615–33756 | 142 | — | &mut self | 1 | 1 | `render_settings_overlay` | `impl WorkspaceWindow` |

_Showing 40 of 1019 — raise `--max-rows` for the rest._

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 37232–38168 | 937 | 16 | 86 | `render_editor_block` | — |
| 23562–24084 | 523 | 11 | 28 | `render_tree` | `impl WorkspaceWindow` |
| 4203–5080 | 878 | 10 | 37 | `section_content` | `impl SettingsWindow` |
| 24086–24580 | 495 | 10 | 18 | `render_flat_files` | `impl WorkspaceWindow` |
| 27799–28023 | 225 | 10 | 10 | `render_tabbar` | `impl WorkspaceWindow` |
| 3364–3434 | 71 | 10 | 6 | `set_plugin_enabled` | `impl SettingsWindow` |
| 28306–28653 | 348 | 9 | 16 | `render_git_history_popup` | `impl WorkspaceWindow` |
| 36946–37230 | 285 | 9 | 13 | `render_inline_title_block` | — |
| 14960–15098 | 139 | 9 | 16 | `apply_search_result` | `impl WorkspaceWindow` |
| 13238–13332 | 95 | 9 | 16 | `handle_vault_switcher_key` | `impl WorkspaceWindow` |
| 33827–34496 | 670 | 8 | 35 | `render_context_menu` | `impl WorkspaceWindow` |
| 27088–27524 | 437 | 8 | 11 | `render_global_search` | `impl WorkspaceWindow` |
| 18337–18714 | 378 | 8 | 51 | `apply_git_result` | `impl WorkspaceWindow` |
| 19099–19377 | 279 | 8 | 31 | `apply_save_result` | `impl WorkspaceWindow` |
| 24582–24831 | 250 | 8 | 10 | `render_git_changes_sidebar` | `impl WorkspaceWindow` |
| 10660–10888 | 229 | 8 | 20 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 10408–10619 | 212 | 8 | 33 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 25229–25394 | 166 | 8 | 9 | `render_sidebar` | `impl WorkspaceWindow` |
| 27526–27684 | 159 | 8 | 10 | `render_document_breadcrumbs` | `impl WorkspaceWindow` |
| 28685–28801 | 117 | 8 | 15 | `sync_editor_list` | `impl WorkspaceWindow` |
| 17297–17375 | 79 | 8 | 8 | `start_pending_editor_scroll_tween` | `impl WorkspaceWindow` |
| 21506–21558 | 53 | 8 | 6 | `on_save_note` | `impl WorkspaceWindow` |
| 3085–3136 | 52 | 8 | 4 | `install_local_theme` | `impl SettingsWindow` |
| 28231–28279 | 49 | 8 | 5 | `page_control` | `impl WorkspaceWindow` |
| 35767–36530 | 764 | 7 | 31 | `render` | `impl Render for EditorSurface` |
| 31286–31768 | 483 | 7 | 41 | `render_spotlight` | `impl WorkspaceWindow` |
| 9654–10108 | 455 | 7 | 58 | `apply_event` | `impl WorkspaceWindow` |
| 6839–7234 | 396 | 7 | 16 | `new` | `impl WorkspaceWindow` |
| 12116–12217 | 102 | 7 | 10 | `reveal_active_caret` | `impl WorkspaceWindow` |
| 10313–10406 | 94 | 7 | 13 | `handle_external_deltas` | `impl WorkspaceWindow` |
| 22384–22461 | 78 | 7 | 9 | `spawn_create_with_parent` | `impl WorkspaceWindow` |
| 19500–19574 | 75 | 7 | 4 | `spawn_workspace_switch` | `impl WorkspaceWindow` |
| 1965–2024 | 60 | 7 | 5 | `open_path` | `impl LandingWindow` |
| 12048–12092 | 45 | 7 | 4 | `animate_far_offscreen_enter_to_caret` | `impl WorkspaceWindow` |
| 12521–12557 | 37 | 7 | 6 | `default_rename_stem` | `impl WorkspaceWindow` |
| 29958–30599 | 642 | 6 | 23 | `render_read_aloud_launch_panel` | `impl WorkspaceWindow` |
| 28926–29094 | 169 | 6 | 16 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 3601–3744 | 144 | 6 | 3 | `render_standalone_font_picker` | `impl SettingsWindow` |
| 32142–32282 | 141 | 6 | 3 | `render_font_picker` | `impl WorkspaceWindow` |
| 39264–39384 | 121 | 6 | 13 | `start_initial_index` | — |

_Showing 40 of 1019 — raise `--max-rows` for the rest._

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 37232–38168 | 937 | 86 | 87 | 16 | `render_editor_block` | — |
| 9654–10108 | 455 | 58 | 59 | 7 | `apply_event` | `impl WorkspaceWindow` |
| 11552–11863 | 312 | 53 | 54 | 5 | `on_key_down` | `impl WorkspaceWindow` |
| 18337–18714 | 378 | 51 | 52 | 8 | `apply_git_result` | `impl WorkspaceWindow` |
| 7236–7555 | 320 | 44 | 45 | 4 | `tick` | `impl WorkspaceWindow` |
| 31286–31768 | 483 | 41 | 42 | 7 | `render_spotlight` | `impl WorkspaceWindow` |
| 4203–5080 | 878 | 37 | 38 | 10 | `section_content` | `impl SettingsWindow` |
| 33827–34496 | 670 | 35 | 36 | 8 | `render_context_menu` | `impl WorkspaceWindow` |
| 10408–10619 | 212 | 33 | 34 | 8 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 35767–36530 | 764 | 31 | 32 | 7 | `render` | `impl Render for EditorSurface` |
| 19099–19377 | 279 | 31 | 32 | 8 | `apply_save_result` | `impl WorkspaceWindow` |
| 12353–12475 | 123 | 29 | 30 | 5 | `handle_rename_key` | `impl WorkspaceWindow` |
| 23562–24084 | 523 | 28 | 29 | 11 | `render_tree` | `impl WorkspaceWindow` |
| 29958–30599 | 642 | 23 | 24 | 6 | `render_read_aloud_launch_panel` | `impl WorkspaceWindow` |
| 13965–14075 | 111 | 22 | 23 | 4 | `handle_spotlight_key` | `impl WorkspaceWindow` |
| 10660–10888 | 229 | 20 | 21 | 8 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 29426–29897 | 472 | 19 | 20 | 4 | `render_find_in_file` | `impl WorkspaceWindow` |
| 24086–24580 | 495 | 18 | 19 | 10 | `render_flat_files` | `impl WorkspaceWindow` |
| 8175–8243 | 69 | 18 | 19 | 4 | `read_aloud_buffer_debug_line` | `impl WorkspaceWindow` |
| 32374–33105 | 732 | 17 | 18 | 5 | `render_settings_content` | `impl WorkspaceWindow` |
| 6839–7234 | 396 | 16 | 17 | 7 | `new` | `impl WorkspaceWindow` |
| 28306–28653 | 348 | 16 | 17 | 9 | `render_git_history_popup` | `impl WorkspaceWindow` |
| 28926–29094 | 169 | 16 | 17 | 6 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 14960–15098 | 139 | 16 | 17 | 9 | `apply_search_result` | `impl WorkspaceWindow` |
| 13238–13332 | 95 | 16 | 17 | 9 | `handle_vault_switcher_key` | `impl WorkspaceWindow` |
| 8267–8295 | 29 | 16 | 17 | 2 | `read_aloud_timeline_bucket_color` | `impl WorkspaceWindow` |
| 14829–14958 | 130 | 15 | 16 | 5 | `maybe_dispatch_search` | `impl WorkspaceWindow` |
| 28685–28801 | 117 | 15 | 16 | 8 | `sync_editor_list` | `impl WorkspaceWindow` |
| 20917–21062 | 146 | 14 | 15 | 4 | `scrollbar_metrics` | `impl WorkspaceWindow` |
| 12811–12924 | 114 | 14 | 15 | 6 | `spawn_file_operation` | `impl WorkspaceWindow` |
| 14664–14776 | 113 | 14 | 15 | 5 | `activate_search_selection` | `impl WorkspaceWindow` |
| 13082–13152 | 71 | 14 | 15 | 2 | `handle_global_search_key` | `impl WorkspaceWindow` |
| 15672–15727 | 56 | 14 | 15 | 4 | `handle_find_key` | `impl WorkspaceWindow` |
| 36946–37230 | 285 | 13 | 14 | 9 | `render_inline_title_block` | — |
| 39264–39384 | 121 | 13 | 14 | 6 | `start_initial_index` | — |
| 23466–23560 | 95 | 13 | 14 | 6 | `confirm_external_close_save` | `impl WorkspaceWindow` |
| 10313–10406 | 94 | 13 | 14 | 7 | `handle_external_deltas` | `impl WorkspaceWindow` |
| 26083–26432 | 350 | 12 | 13 | 3 | `render_read_aloud_sidebar` | `impl WorkspaceWindow` |
| 31854–32040 | 187 | 12 | 13 | 5 | `render_vault_switcher` | `impl WorkspaceWindow` |
| 14377–14527 | 151 | 12 | 13 | 5 | `refresh_spotlight_fast` | `impl WorkspaceWindow` |

_Showing 40 of 1019 — raise `--max-rows` for the rest._

**`.unwrap()` / `.expect()` sites** — panic paths

| Lines | Len | Sites | Name | Parent |
| --- | ---: | ---: | --- | --- |
| 40400–40427 | 28 | 4 | `spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited_word` | `tests` |
| 18337–18714 | 378 | 3 | `apply_git_result` | `impl WorkspaceWindow` |
| 40023–40064 | 42 | 3 | `the_old_line_interpolation_slips_after_the_animation_ends` | `tests` |
| 39831–39872 | 42 | 3 | `a_page_target_lands_inside_the_block_that_contains_it` | `tests` |
| 41005–41038 | 34 | 3 | `drag_selection_resolves_the_closest_row_outside_the_painted_band` | `tests` |
| 40429–40443 | 15 | 3 | `spellcheck_rebase_drops_ranges_crossed_by_deletion` | `tests` |
| 12591–12685 | 95 | 2 | `commit_rename` | `impl WorkspaceWindow` |
| 39976–40021 | 46 | 2 | `a_page_turn_animates_as_one_decelerating_motion_in_both_directions` | `tests` |
| 5886–5924 | 39 | 2 | `get_or_insert_with` | `impl EditorPreparedBlockCache` |
| 5958–5993 | 36 | 2 | `get_or_insert_with` | `impl EditorShapedLineCache` |
| 6027–6062 | 36 | 2 | `get_or_insert_with` | `impl EditorNumberShapeCache` |
| 39575–39599 | 25 | 2 | `a_page_step_is_one_viewport_less_the_overlap` | `tests` |
| 41087–41128 | 42 | 2 | `drag_selection_autoscroll_ramps_from_the_viewport_edges` | `tests` |
| 41432–41456 | 25 | 2 | `table_cells_wrap_and_align_on_the_text_instead_of_the_block` | `iteration33_table_layout_tests` |
| 10660–10888 | 229 | 1 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 39264–39384 | 121 | 1 | `start_initial_index` | — |
| 22646–22705 | 60 | 1 | `maybe_persist_session` | `impl WorkspaceWindow` |
| 22722–22780 | 59 | 1 | `maybe_persist_decorations` | `impl WorkspaceWindow` |
| 39200–39262 | 63 | 1 | `start_watcher_service` | — |
| 1246–1272 | 27 | 1 | `breadcrumb_parts` | — |
| 40066–40112 | 47 | 1 | `a_page_up_animates_from_the_reader_onto_the_remembered_position` | `tests` |
| 39785–39829 | 45 | 1 | `a_page_step_is_the_same_distance_however_old_the_frame_is` | `tests` |
| 12762–12776 | 15 | 1 | `advance_pending_file_operation` | `impl WorkspaceWindow` |
| 19472–19486 | 15 | 1 | `advance_pending_vault_switch` | `impl WorkspaceWindow` |
| 41458–41491 | 34 | 1 | `table_column_metrics_are_cached_per_table_and_typography` | `iteration33_table_layout_tests` |
| 41525–41543 | 19 | 1 | `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_characters` | `iteration27_rename_tests` |
| 41249–41261 | 13 | 1 | `match_centred_window_keeps_the_match_and_spends_the_slack_before_it` | `tests` |
| 41143–41153 | 11 | 1 | `platform_text_input_prefers_nonempty_editor_selection_over_collapsed_native_range` | `tests` |
| 41263–41273 | 11 | 1 | `match_centred_window_places_the_match_left_of_centre` | `tests` |
| 41208–41217 | 10 | 1 | `code_block_header_controls_are_owned_only_by_opening_fence` | `tests` |
| 41219–41226 | 8 | 1 | `code_block_copy_range_does_not_skip_source_without_opening_newline` | `tests` |
| 41275–41282 | 8 | 1 | `match_centred_window_never_clips_the_front_of_a_long_match` | `tests` |
| 41284–41289 | 6 | 1 | `match_centred_window_clamps_at_the_end_of_the_value` | `tests` |

<a id="f0-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

1019 node(s), 1796 resolved edge(s). 7665 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

| Name | Line | Kind | Callers | Called by (sample) |
| --- | ---: | --- | ---: | --- |
| `show_notice` | 7562 | method | 68 | `tick`, `configure_read_aloud_plugin`, `approve_pending_tts_consent`, `toggle_read_aloud`, `start_next_read_aloud_render` |
| `ui_text_px` | 38888 | fn | 63 | `render_vault_manager_context_menu`, `render_recent_vaults`, `landing_action_row`, `render`, `render_standalone_font_picker` |
| `reset_caret_blink` | 7557 | method | 30 | `follow_read_aloud_position`, `navigate_to_file`, `open_empty_tab`, `activate_tab_flow`, `navigate_history` |
| `persist_app_settings` | 20000 | method | 26 | `select_read_aloud_provider`, `cycle_read_aloud_voice`, `cycle_read_aloud_model`, `adjust_read_aloud_speed`, `cycle_read_aloud_style` |
| `editor_is_historical_preview` | 18018 | method | 24 | `capture_active_view_state`, `capture_live_view_state_if_changed`, `begin_editor_selection`, `begin_editor_click_selection`, `extend_editor_selection` |
| `mark_session_dirty` | 22636 | method | 19 | `apply_event`, `apply_reconciled_vault`, `navigate_to_file`, `open_empty_tab`, `activate_tab_flow` |
| `clamp_char_boundary` | 38446 | fn | 18 | `excerpt_around_ranges_to_width`, `head_cut`, `estimate_read_aloud_offset`, `reload_document_preserving_view`, `restore_active_view_state` |
| `search_accepts_platform_input` | 13334 | method | 16 | `update_search_input_drag`, `on_undo`, `on_redo`, `on_copy`, `on_cut` |
| `utf8_offset_for_utf16_in_str` | 38852 | fn | 16 | `replace_vault_switcher_text`, `handle_vault_switcher_key`, `search_input_adjacent_caret_utf16`, `replace_search_input_text`, `replace_find_text` |
| `vault_switcher_accepts_platform_input` | 13154 | method | 15 | `on_key_down`, `zoom_shortcut_targets_editor`, `on_copy`, `on_cut`, `on_paste` |
| `active_filter_target` | 13510 | method | 14 | `on_key_down`, `on_copy`, `on_cut`, `on_paste`, `on_paste_plain_text` |
| `editor_is_read_only` | 16695 | method | 14 | `plugin_transform_preflight`, `toggle_task_checkbox_at`, `on_key_down`, `editor_accepts_platform_input`, `apply_spell_popup_result` |
| `normalized_search_input_utf16_range` | 13349 | method | 13 | `search_input_caret_utf16`, `begin_search_input_pointer`, `move_search_input_caret`, `move_search_input_caret_to_edge`, `replace_search_input_text` |
| `filter_field` | 13495 | method | 12 | `active_filter_target`, `filter_accepts_platform_input`, `filter_utf16_for_point`, `begin_filter_pointer`, `update_filter_drag` |
| `filter_field_mut` | 13503 | method | 12 | `focus_filter`, `release_filter_fields`, `begin_filter_pointer`, `update_filter_drag`, `move_filter_caret` |
| `find_accepts_platform_input` | 15980 | method | 12 | `on_copy`, `on_cut`, `on_paste`, `on_paste_plain_text`, `on_select_all` |
| `invalidate_search_dispatch` | 14127 | method | 11 | `search_query_mutated`, `close_spotlight`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |
| `stop_read_aloud` | 9151 | method | 10 | `tick`, `cycle_read_aloud_provider`, `cycle_read_aloud_style`, `cycle_read_aloud_request_mode`, `configure_read_aloud_plugin` |
| `sync_reveal_to_active_cursor` | 11957 | method | 10 | `toggle_task_checkbox_at`, `on_key_down`, `platform_edit_applied`, `restore_git_preview`, `apply_markdown_wrap` |
| `persist_vault_metadata` | 19962 | method | 10 | `apply_event`, `ensure_manual_tree_order_seeded`, `ensure_manual_flat_file_order_seeded`, `rewrite_vault_metadata_path_prefix`, `remove_vault_metadata_path_prefix` |
| `refresh_spotlight_fast` | 14377 | method | 9 | `apply_reconciled_vault`, `search_query_mutated`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |
| `queue_save` | 19048 | method | 9 | `begin_file_operation`, `request_git_commit`, `maybe_autosave`, `apply_save_result`, `request_vault_switch` |
| `editor_focus_mode_active` | 28137 | method | 9 | `navigate_to_file`, `maybe_dispatch_minimap`, `minimap_should_reserve`, `persist_vault_presentation`, `render_topbar` |
| `normalized_vault_switcher_utf16_range` | 13158 | method | 8 | `vault_switcher_caret_utf16`, `replace_vault_switcher_text`, `handle_vault_switcher_key`, `vault_switcher_selected_text`, `text_for_range` |
| `scrollbar_metrics` | 20917 | method | 8 | `minimap_scroll_progress`, `begin_minimap_gesture`, `update_minimap_drag`, `begin_scrollbar_drag`, `jump_scrollbar_from_pointer` |
| `rename_selection_range` | 38565 | fn | 8 | `handle_rename_key`, `copy_rename_selection`, `cut_rename_selection`, `render_tree`, `render_flat_files` |
| `read_aloud_backend_from_settings` | 7643 | method | 7 | `cycle_read_aloud_voice`, `cycle_read_aloud_model`, `toggle_read_aloud`, `toggle_read_aloud_recording`, `reload_plugin_catalog` |
| `disable_read_aloud_follow_for_manual_scroll` | 7828 | method | 7 | `update_editor_drag_autoscroll`, `scroll_editor_from_minimap_wheel`, `page_editor_viewport`, `update_minimap_drag`, `arm_scrollbar_drag` |
| `reset_read_aloud_clock` | 7924 | method | 7 | `close_read_aloud_panel`, `start_read_aloud_plan`, `toggle_read_aloud`, `seek_read_aloud_to`, `stop_read_aloud` |
| `show_read_only_edit_notice` | 16722 | method | 7 | `on_key_down`, `apply_spell_popup_result`, `apply_find_replacement`, `cut_editor_selection`, `paste_editor_clipboard_inner` |
| `unix_now_ms` | 1218 | fn | 6 | `navigate_to_file`, `activate_tab_flow`, `navigate_history`, `refresh_spotlight_fast`, `execute_spotlight_command` |
| `trailing_ellipsis_to_width` | 1681 | fn | 6 | `excerpt_around_ranges_to_width`, `head_cut`, `render_flat_files`, `render_outline_pane`, `render_global_search` |
| `match_centred_char_window` | 1851 | fn | 6 | `excerpt_around_ranges_to_width`, `match_centred_window_keeps_the_match_and_spends_the_slack_before_it`, `match_centred_window_places_the_match_left_of_centre`, `match_centred_window_never_clips_the_front_of_a_long_match`, `match_centred_window_clamps_at_the_end_of_the_value` |
| `show_find_event` | 7604 | method | 6 | `replace_active_find_match`, `replace_active_find_match_and_navigate`, `replace_all_find_matches`, `apply_find_replacement`, `apply_find_result` |
| `navigate_to_file` | 10927 | method | 6 | `reveal_read_aloud_file`, `apply_event`, `spawn_open_note`, `activate_search_selection`, `open_link_at` |
| `capture_active_view_state` | 11071 | method | 6 | `navigate_to_file`, `open_empty_tab`, `activate_tab_flow`, `navigate_history`, `close_tab` |
| `platform_edit_applied` | 11912 | method | 6 | `apply_transform_preview`, `replace_spelling`, `apply_find_replacement`, `paste_editor_clipboard_inner`, `replace_text_in_range` |
| `commit_rename` | 12591 | method | 6 | `on_tree_click`, `open_tree_context_menu`, `handle_rename_key`, `on_quick_open`, `activate_global_search` |
| `release_filter_fields` | 13595 | method | 6 | `begin_search_input_pointer`, `open_find_in_file`, `open_find_replace`, `on_quick_open`, `activate_global_search` |
| `refresh_global_search_fast` | 14529 | method | 6 | `apply_reconciled_vault`, `search_query_mutated`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |

_Showing 40 of 148 — raise `--max-rows` for the rest._

_15 name(s) reached the caller threshold but are defined more than once (`new`, `new`, `font_family_for_target`, `next_stamp`, `compact_lru_if_needed`, `prune`, `next_stamp`, `compact_lru_if_needed`, `prune`, `next_stamp`, `compact_lru_if_needed`, `prune`), so their
in-degree describes the name rather than any one function. They are listed under the
collisions below instead._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

| Name | Lines | Len | Callees | Calls (sample) |
| --- | --- | ---: | ---: | --- |
| `render` | 36534–36771 | 238 | 73 | `editor_focus_mode_active`, `on_close_tab`, `on_copy`, `on_cut`, `on_find_in_file`, `on_insert_separator` |
| `tick` | 7236–7555 | 320 | 43 | `apply_deferred_session_dirty`, `apply_event`, `apply_find_result`, `apply_git_result`, `apply_minimap_result`, `apply_plugin_result` |
| `on_key_down` | 11552–11863 | 312 | 28 | `active_caret_is_far_offscreen`, `active_filter_target`, `animate_far_offscreen_enter_to_caret`, `apply_markdown_wrap`, `cancel_pending_caret_reveal`, `cancel_transform_preview` |
| `render` | 35767–36530 | 764 | 18 | `code_block_copy_range`, `code_block_rounding`, `editor_block_has_dynamic_decorations`, `editor_block_is_shaped_line_eligible`, `editor_offset_for_pointer`, `editor_pointer_row_for_point` |
| `render_tree` | 23562–24084 | 523 | 17 | `clamp_char_boundary`, `external_entry_statuses`, `external_status_control`, `filter_match_highlights`, `new`, `rename_finish_selection` |
| `render_flat_files` | 24086–24580 | 495 | 17 | `clamp_char_boundary`, `external_entry_statuses`, `external_status_control`, `filter_match_highlights`, `flat_node_display_name`, `new` |
| `apply_event` | 9654–10108 | 455 | 16 | `advance_pending_file_operation`, `apply_pending_search_jump`, `apply_reconciled_vault`, `begin_rename_on`, `close_pending_tabs_for_document`, `expand_tree_ancestors_for_file` |
| `apply_save_result` | 19099–19377 | 279 | 16 | `advance_pending_file_operation`, `advance_pending_git_commit`, `advance_pending_vault_switch`, `cancel_pending_file_operation_for`, `cancel_pending_vault_switch_for`, `close_pending_tabs_for_document` |
| `render_global_search` | 27088–27524 | 437 | 15 | `excerpt_around_ranges_to_width`, `loading_spinner_glyph`, `new`, `normalized_search_input_utf16_range`, `prepare_search_result_rows`, `render_search_correction_strip` |
| `navigate_to_file` | 10927–10977 | 51 | 14 | `apply_pending_search_jump`, `capture_active_view_state`, `editor_focus_mode_active`, `ensure_note_loaded`, `mark_session_dirty`, `persist_vault_presentation` |
| `render_sidebar` | 25229–25394 | 166 | 14 | `collapse_tree_button`, `new_folder_button`, `new_note_button`, `render_flat_files`, `render_git_changes_sidebar`, `render_git_sidebar_callout` |
| `render_spotlight` | 31286–31768 | 483 | 13 | `display_path_item_detail`, `loading_spinner_glyph`, `new`, `normalized_search_input_utf16_range`, `render_search_correction_strip`, `render_spotlight_content_row` |
| `replace_and_mark_text_in_range` | 35105–35199 | 95 | 13 | `active_filter_target`, `editor_is_read_only`, `editor_platform_replacement_range`, `find_accepts_platform_input`, `platform_edit_applied`, `replace_filter_text` |
| `handle_rename_key` | 12353–12475 | 123 | 12 | `commit_rename`, `copy_rename_selection`, `cut_rename_selection`, `delete_rename_selection`, `next_char_boundary`, `paste_rename_clipboard` |
| `execute_spotlight_command` | 14624–14662 | 39 | 12 | `close_spotlight`, `enter_current_file_spotlight_scope`, `mark_session_dirty`, `on_new_folder`, `on_new_note`, `on_open_settings` |
| `render_read_aloud_launch_panel` | 29958–30599 | 642 | 12 | `compact_single_line_preview`, `display_name_for_path`, `middle_ellipsis`, `read_aloud_backend_from_settings`, `read_aloud_buffer_state_color`, `read_aloud_recording_debug_line` |
| `replace_text_in_range` | 35032–35103 | 72 | 12 | `active_filter_target`, `editor_is_read_only`, `editor_platform_replacement_range`, `find_accepts_platform_input`, `platform_edit_applied`, `replace_filter_text` |
| `bounds_for_range` | 35201–35297 | 97 | 12 | `active_filter_target`, `editor_block_layout_for_line`, `editor_body_layout_local_byte`, `editor_source_offset_from_utf16`, `filter_field`, `new` |
| `prepare_editor_surface` | 28926–29094 | 169 | 11 | `cancel_pending_caret_reveal`, `centre_editor_list_on_top`, `centred_scroll_row_offset`, `document_language_for_path`, `editor_block_for_offset`, `ensure_active_caret_visible_after_edit` |
| `render_activity_rail` | 31003–31047 | 45 | 11 | `ordered_activity_rail_plugin_commands`, `ordered_activity_rail_system_keys`, `rail_flat_files_button`, `rail_git_changes_button`, `rail_open_vault_button`, `rail_plugin_button` |
| `apply_reconciled_vault` | 10110–10182 | 73 | 10 | `handle_external_deltas`, `mark_session_dirty`, `reconcile_manual_created_paths`, `refresh_external_quick_open_items`, `refresh_global_search_fast`, `refresh_spotlight_fast` |
| `navigate_history` | 11031–11069 | 39 | 10 | `capture_active_view_state`, `ensure_note_loaded`, `mark_session_dirty`, `request_sidebar_reveal_for_active_file`, `reset_caret_blink`, `reset_git_view_for_navigation` |
| `handle_spotlight_key` | 13965–14075 | 111 | 10 | `activate_search_selection`, `apply_search_input_history`, `close_spotlight`, `delete_search_input_text`, `enter_current_file_spotlight_scope`, `enter_spotlight_scope` |
| `on_copy` | 21976–21993 | 18 | 10 | `active_filter_target`, `copy_editor_selection`, `copy_filter_selection`, `copy_find_selection`, `copy_rename_selection`, `copy_search_input_selection` |
| `on_cut` | 21994–22011 | 18 | 10 | `active_filter_target`, `cut_editor_selection`, `cut_filter_selection`, `cut_find_selection`, `cut_rename_selection`, `cut_search_input_selection` |
| `on_paste` | 22012–22029 | 18 | 10 | `active_filter_target`, `find_accepts_platform_input`, `paste_editor_clipboard`, `paste_filter_clipboard`, `paste_find_clipboard`, `paste_rename_clipboard` |
| `on_paste_plain_text` | 22030–22050 | 21 | 10 | `active_filter_target`, `find_accepts_platform_input`, `paste_editor_clipboard_literal`, `paste_filter_clipboard`, `paste_find_clipboard`, `paste_rename_clipboard` |
| `on_select_all` | 22051–22070 | 20 | 10 | `active_filter_target`, `find_accepts_platform_input`, `search_accepts_platform_input`, `select_all_editor`, `select_all_filter`, `select_all_find` |
| `text_for_range` | 34849–34899 | 51 | 10 | `active_filter_target`, `editor_source_range_from_utf16`, `editor_utf16_range_from_source`, `filter_field`, `find_accepts_platform_input`, `normalized_search_input_utf16_range` |

**Name collisions** — the same name defined more than once. Every edge to an
`ambiguous` name is ambiguous in this map; a `cfg` alternative pair is one function
per target and is not.

| Name | Definitions | Note | Locations |
| --- | ---: | --- | --- |
| `apply_editor_font_preset` | 2 | ambiguous | impl SettingsWindow:3569, impl WorkspaceWindow:32088 |
| `compact_lru_if_needed` | 3 | ambiguous | impl EditorPreparedBlockCache:5926, impl EditorShapedLineCache:5995, impl EditorNumberShapeCache:6064 |
| `floating_windows_caption` | 2 | `cfg` alternatives | (top level):391, (top level):408 |
| `font_family_for_target` | 2 | ambiguous | impl SettingsWindow:3519, impl WorkspaceWindow:32042 |
| `get_or_insert_with` | 3 | ambiguous | impl EditorPreparedBlockCache:5886, impl EditorShapedLineCache:5958, impl EditorNumberShapeCache:6027 |
| `new` | 4 | ambiguous | impl LandingWindow:1907, impl SettingsWindow:2856, impl EditorSurface:6114, impl WorkspaceWindow:6839 |
| `next_stamp` | 3 | ambiguous | impl EditorPreparedBlockCache:5881, impl EditorShapedLineCache:5953, impl EditorNumberShapeCache:6022 |
| `prune` | 3 | ambiguous | impl EditorPreparedBlockCache:5934, impl EditorShapedLineCache:6003, impl EditorNumberShapeCache:6072 |
| `render` | 6 | ambiguous | impl Render for LandingWindow:2345, impl Render for SettingsWindow:5084, impl Render for ControlTooltip:6238, impl Render for TtsRenderQueueTooltip:6285, impl Render for EditorSurface:35767, impl Render for WorkspaceWindow:36534 |
| `set_font_family` | 2 | ambiguous | impl SettingsWindow:3528, impl WorkspaceWindow:32071 |
| `title` | 2 | ambiguous | impl SettingsSection:2719, impl FontSettingTarget:2768 |

**Isolated** — 90 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `tab_label_color_name` | fn | 1169–1180 | — | — |
| `for_vault_manager` | method | 1923–1942 | pub | `impl LandingWindow` |
| `with_error` | method | 1944–1963 | pub | `impl LandingWindow` |
| `open_vault` | method | 2026–2037 | — | `impl LandingWindow` |
| `open_path_in_new_window` | method | 2054–2065 | — | `impl LandingWindow` |
| `remove_recent_vault` | method | 2067–2083 | — | `impl LandingWindow` |
| `show_sync_mock` | method | 2164–2168 | — | `impl LandingWindow` |
| `show_language_mock` | method | 2170–2174 | — | `impl LandingWindow` |
| `title` | method | 2719–2730 | — | `impl SettingsSection` |
| `preference` | method | 2732–2743 | — | `impl SettingsSection` |
| `title` | method | 2768–2775 | — | `impl FontSettingTarget` |
| `commit_theme_preview` | method | 3024–3048 | — | `impl SettingsWindow` |
| `cancel_theme_preview` | method | 3050–3058 | pub | `impl SettingsWindow` |
| `reload_themes` | method | 3060–3083 | — | `impl SettingsWindow` |
| `install_local_theme` | method | 3085–3136 | — | `impl SettingsWindow` |
| `run_plugin_command_from_settings` | method | 3151–3166 | — | `impl SettingsWindow` |
| `configure_read_aloud_from_settings` | method | 3168–3208 | — | `impl SettingsWindow` |
| `clear_read_aloud_consent_for_plugin` | method | 3210–3236 | — | `impl SettingsWindow` |
| `set_plugin_secret_from_clipboard` | method | 3238–3278 | — | `impl SettingsWindow` |
| `clear_plugin_secret` | method | 3280–3308 | — | `impl SettingsWindow` |
| `source` | method | 5285–5292 | — | `impl FileOperationKind` |
| `progress_message` | method | 5294–5301 | — | `impl FileOperationKind` |
| `index_for_position` | method | 5610–5630 | — | `impl EditorTextLayout` |
| `block` | method | 5647–5649 | — | `impl EditorBlockLayout` |
| `get` | method | 5847–5859 | — | `impl EditorTableMetricsCache` |
| `insert` | method | 5861–5877 | — | `impl EditorTableMetricsCache` |
| `confirm_code_copy` | method | 7569–7602 | — | `impl WorkspaceWindow` |
| `minimize_read_aloud_panel` | method | 8101–8107 | — | `impl WorkspaceWindow` |
| `close_read_aloud_settings` | method | 8128–8131 | — | `impl WorkspaceWindow` |
| `cancel_pending_tts_consent` | method | 8396–8399 | — | `impl WorkspaceWindow` |
| `begin_move` | method | 12963–12976 | — | `impl WorkspaceWindow` |
| `reveal_in_file_manager` | method | 13041–13056 | — | `impl WorkspaceWindow` |
| `end_search_input_drag` | method | 13479–13481 | — | `impl WorkspaceWindow` |
| `end_filter_drag` | method | 13673–13675 | — | `impl WorkspaceWindow` |
| `set_find_options` | method | 16117–16130 | — | `impl WorkspaceWindow` |
| `toggle_find_bar_width` | method | 16341–16345 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_list_offset` | method | 17043–17064 | — | `impl WorkspaceWindow` |
| `begin_tree_drag_candidate` | method | 19828–19840 | — | `impl WorkspaceWindow` |
| `update_tree_drag` | method | 19842–19858 | — | `impl WorkspaceWindow` |
| `attach_file_tooltip_preview` | method | 20199–20220 | — | `impl WorkspaceWindow` |

</details>

_Showing 40 of 90 — raise `--max-rows` for the rest._

<a id="f0-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

| Items | Span | Lines | % file | Sample |
| ---: | --- | ---: | ---: | --- |
| 913 | 304–41946 | 37319 | 89.0% | `windows_caption_cluster`, `caption_button`, `floating_windows_caption`, `floating_windows_caption` |
| 4 | 2977–3022 | 43 | 0.1% | `begin_theme_preview`, `preview_theme_mode`, `preview_theme_variant`, `preview_default_theme` |

<details><summary>Cluster membership</summary>

**Cluster 1 — 913 items**

- `windows_caption_cluster` — 304–359
- `caption_button` — 361–389
- `floating_windows_caption` — 391–406
- `floating_windows_caption` — 408–414
- `split_activity_rail_plugins` — 473–490
- `rail_section_divider` — 492–506
- `find_field_slot` — 755–761
- `editor_scroll_eased` — 763–779
- `editor_scroll_tween_line` — 781–793
- `editor_page_target_y` — 795–813
- `editor_page_offset_for_y` — 815–896
- `at` — 924–931
- `editor_page_down_path` — 934–946
- `editor_page_up_path` — 948–962
- `editor_list_offsets_match` — 964–970
- `loading_spinner_glyph` — 980–995
- `search_result_tooltip_key` — 997–1003
- `spotlight_title_text` — 1005–1025
- `spotlight_highlight_terms` — 1027–1035
- `activity_rail_plugin_key` — 1037–1039
- `ordered_visible_activity_rail_keys` — 1041–1054
- `reordered_activity_rail_preference` — 1056–1103
- `minimap_wheel_scroll_distance` — 1105–1107
- `tree_label_color` — 1119–1129
- `tab_ground` — 1141–1167
- `selection_highlight_halves` — 1182–1216
- `unix_now_ms` — 1218–1224
- `git_auto_commit_interval_label` — 1226–1233
- `next_git_auto_commit_interval` — 1235–1244
- `breadcrumb_parts` — 1246–1272
- `middle_ellipsis` — 1274–1285
- `relative_modified_label` — 1287–1306
- `soft_wrap_filename` — 1308–1324
- `effective_external_status` — 1357–1366
- `external_entry_needs_save_as` — 1368–1381
- `external_status_color` — 1383–1405
- `external_status_has_dot` — 1407–1413
- `external_status_control` — 1415–1482
- `flat_node_display_name` — 1484–1507
- `flat_row_preview` — 1523–1547
- `flat_preview_window` — 1549–1564
- `rebase_source_ranges_after_edit` — 1566–1606
- `normalize_editor_paste_text` — 1615–1620
- `shaped_single_line_width` — 1622–1645
- `filter_match_highlights` — 1647–1679
- `trailing_ellipsis_to_width` — 1681–1726
- `excerpt_around_ranges_to_width` — 1728–1849
- `head_cut` — 1752–1772
- `match_centred_char_window` — 1851–1888
- `new` — 1907–1921
- `open_path` — 1965–2024
- `open_system_external_vault` — 2039–2052
- `render_vault_manager_context_menu` — 2085–2162
- `render_recent_vaults` — 2176–2279
- `landing_action_row` — 2281–2341
- `render` — 2345–2559
- `from_preference` — 2745–2756
- `validate_tts_manifest_exports` — 2800–2853
- `new` — 2856–2922
- `apply_to_workspace` — 2924–2975
- _… and 853 more_

**Cluster 2 — 4 items**

- `begin_theme_preview` — 2977–2981
- `preview_theme_mode` — 2983–2996
- `preview_theme_variant` — 2998–3014
- `preview_default_theme` — 3016–3022

</details>

**Name-prefix regions of `impl WorkspaceWindow`** — the first `snake_case` word of each method name.
A cheap view of the themes the impl mixes; a prefix with many methods and many lines is
a module waiting to be extracted. Percentages are of the impl's method lines, not of its
whole span.

| Prefix | Methods | Lines | % of methods | Span |
| --- | ---: | ---: | ---: | --- |
| `render_…` | 52 | 9390 | 34.4% | 20289–34814 |
| `apply_…` | 25 | 2098 | 7.7% | 9485–32098 |
| `maybe_…` | 12 | 838 | 3.1% | 10660–22780 |
| `on_…` | 49 | 754 | 2.8% | 9244–22562 |
| `editor_…` | 31 | 716 | 2.6% | 11439–28141 |
| `request_…` | 19 | 647 | 2.4% | 10184–23394 |
| `handle_…` | 9 | 646 | 2.4% | 10313–15727 |
| `begin_…` | 20 | 589 | 2.2% | 11330–29269 |
| `new_…` | 3 | 454 | 1.7% | 6839–26724 |
| `toggle_…` | 22 | 401 | 1.5% | 8084–28208 |
| `spawn_…` | 9 | 385 | 1.4% | 8027–23292 |
| `sync_…` | 10 | 374 | 1.4% | 8751–28801 |
| `tick_…` | 2 | 355 | 1.3% | 7236–11525 |
| `read_…` | 15 | 324 | 1.2% | 7643–9218 |
| `reveal_…` | 10 | 307 | 1.1% | 8540–27065 |
| `replace_…` | 8 | 289 | 1.1% | 13189–16115 |
| `refresh_…` | 4 | 267 | 1.0% | 9160–14571 |
| `update_…` | 11 | 259 | 0.9% | 7984–29295 |
| `rail_…` | 8 | 242 | 0.9% | 26046–31102 |
| `scroll_…` | 7 | 236 | 0.9% | 16347–28924 |
| `activate_…` | 5 | 227 | 0.8% | 10998–27086 |
| `set_…` | 13 | 222 | 0.8% | 7803–32086 |
| `prepare_…` | 2 | 220 | 0.8% | 26950–29094 |
| `reindex_…` | 1 | 212 | 0.8% | 10408–10619 |
| `finish_…` | 6 | 211 | 0.8% | 11885–28893 |
| `open_…` | 12 | 209 | 0.8% | 8077–20477 |
| `move_…` | 8 | 196 | 0.7% | 9115–22251 |
| `minimap_…` | 9 | 167 | 0.6% | 16885–17898 |
| `capture_…` | 5 | 163 | 0.6% | 11071–23267 |
| `commit_…` | 4 | 162 | 0.6% | 12591–18285 |
| `scrollbar_…` | 2 | 160 | 0.6% | 17857–21062 |
| `status_…` | 4 | 152 | 0.6% | 25856–30867 |
| `restore_…` | 5 | 149 | 0.5% | 11159–23206 |
| `ensure_…` | 6 | 145 | 0.5% | 8401–19637 |
| `reload_…` | 3 | 142 | 0.5% | 9365–22520 |
| `navigate_…` | 3 | 141 | 0.5% | 10927–16320 |
| `close_…` | 9 | 133 | 0.5% | 8090–22592 |
| `search_…` | 10 | 133 | 0.5% | 13334–21872 |
| `confirm_…` | 2 | 129 | 0.5% | 7569–23560 |
| `settings_…` | 4 | 128 | 0.5% | 32100–32372 |
| `start_…` | 5 | 124 | 0.5% | 7791–17375 |
| `dispatch_…` | 3 | 118 | 0.4% | 8643–18781 |
| `find_…` | 7 | 117 | 0.4% | 15657–29238 |
| `page_…` | 2 | 116 | 0.4% | 17405–28279 |
| `animate_…` | 2 | 103 | 0.4% | 12048–21284 |
| `cycle_…` | 6 | 101 | 0.4% | 7680–22356 |
| `paste_…` | 8 | 101 | 0.4% | 12500–21957 |
| `right_…` | 5 | 96 | 0.4% | 20527–25854 |
| `disable_…` | 3 | 91 | 0.3% | 7828–22942 |
| `active_…` | 5 | 88 | 0.3% | 9355–28135 |
| `place_…` | 2 | 88 | 0.3% | 19710–19798 |
| `queue_…` | 4 | 88 | 0.3% | 8603–23452 |
| `cancel_…` | 8 | 82 | 0.3% | 8396–23405 |
| `cut_…` | 6 | 79 | 0.3% | 12488–21888 |
| `sidebar_…` | 4 | 74 | 0.3% | 13525–26044 |
| `select_…` | 7 | 71 | 0.3% | 7658–21974 |
| `show_…` | 6 | 71 | 0.3% | 7562–20082 |
| `remove_…` | 2 | 70 | 0.3% | 19679–23371 |
| `drain_…` | 2 | 67 | 0.2% | 7998–8749 |
| `collapse_…` | 1 | 63 | 0.2% | 25958–26020 |
| `enter_…` | 3 | 63 | 0.2% | 14573–20071 |
| `focus_…` | 3 | 62 | 0.2% | 12559–29194 |
| `top_…` | 1 | 60 | 0.2% | 26726–26785 |
| `revalidate_…` | 2 | 59 | 0.2% | 10202–10311 |
| `copy_…` | 6 | 57 | 0.2% | 12477–21880 |
| `record_…` | 2 | 56 | 0.2% | 9594–17790 |
| `end_…` | 7 | 55 | 0.2% | 11434–21328 |
| `filter_…` | 5 | 55 | 0.2% | 13495–13576 |
| `advance_…` | 3 | 53 | 0.2% | 12762–19486 |
| `clear_…` | 5 | 51 | 0.2% | 9082–16268 |
| `edit_…` | 1 | 51 | 0.2% | 22071–22121 |
| `arm_…` | 2 | 50 | 0.2% | 12790–21149 |
| `install_…` | 1 | 49 | 0.2% | 22961–23009 |
| `run_…` | 1 | 49 | 0.2% | 9435–9483 |
| `keep_…` | 2 | 47 | 0.2% | 9220–22491 |
| `persist_…` | 3 | 47 | 0.2% | 19962–20010 |
| `plugin_…` | 2 | 47 | 0.2% | 7620–9315 |
| `estimate_…` | 1 | 46 | 0.2% | 7937–7982 |
| `build_…` | 1 | 45 | 0.2% | 8889–8933 |
| `external_…` | 2 | 44 | 0.2% | 14221–14300 |
| `reset_…` | 4 | 44 | 0.2% | 7557–18112 |
| `extend_…` | 2 | 43 | 0.2% | 11410–11550 |
| `jump_…` | 2 | 42 | 0.2% | 8109–21118 |
| `live_…` | 2 | 42 | 0.2% | 16020–18056 |
| `spell_…` | 1 | 41 | 0.2% | 15307–15347 |
| `execute_…` | 1 | 39 | 0.1% | 14624–14662 |
| `rewrite_…` | 1 | 39 | 0.1% | 19639–19677 |
| `expected_…` | 1 | 38 | 0.1% | 10621–10658 |
| `step_…` | 2 | 38 | 0.1% | 16591–16768 |
| `adjust_…` | 3 | 37 | 0.1% | 7741–32069 |
| `default_…` | 1 | 37 | 0.1% | 12521–12557 |
| `detach_…` | 1 | 37 | 0.1% | 23294–23330 |
| `ordered_…` | 2 | 37 | 0.1% | 24897–24934 |
| `vault_…` | 4 | 36 | 0.1% | 8700–21824 |
| `reobserve_…` | 1 | 34 | 0.1% | 14259–14292 |
| `centre_…` | 2 | 33 | 0.1% | 17123–25600 |
| `save_…` | 1 | 33 | 0.1% | 22526–22558 |
| `zoom_…` | 1 | 31 | 0.1% | 16559–16589 |
| `follow_…` | 1 | 30 | 0.1% | 8509–8538 |
| `tree_…` | 1 | 30 | 0.1% | 25927–25956 |
| `history_…` | 1 | 29 | 0.1% | 28655–28683 |
| `approve_…` | 1 | 27 | 0.1% | 8368–8394 |
| `reconcile_…` | 1 | 27 | 0.1% | 19800–19826 |
| `reorder_…` | 1 | 27 | 0.1% | 24996–25022 |
| `centred_…` | 1 | 26 | 0.1% | 17096–17121 |
| `delete_…` | 2 | 26 | 0.1% | 13700–13963 |
| `expand_…` | 1 | 26 | 0.1% | 22866–22891 |
| `platform_…` | 1 | 25 | 0.1% | 11912–11936 |
| `prefetch_…` | 1 | 25 | 0.1% | 8617–8641 |
| `markdown_…` | 1 | 24 | 0.1% | 21587–21610 |
| `schedule_…` | 3 | 24 | 0.1% | 18114–22716 |
| `discard_…` | 1 | 23 | 0.1% | 23407–23429 |
| `resolve_…` | 1 | 23 | 0.1% | 16231–16253 |
| `attach_…` | 1 | 22 | 0.1% | 20199–20220 |
| `configure_…` | 1 | 22 | 0.1% | 8133–8154 |
| `display_…` | 3 | 22 | 0.1% | 14302–14338 |
| `initialize_…` | 1 | 22 | 0.1% | 18716–18737 |
| `current_…` | 2 | 21 | 0.1% | 14077–18071 |
| `seek_…` | 1 | 21 | 0.1% | 9093–9113 |
| `document_…` | 2 | 20 | 0.1% | 14308–23276 |
| `settle_…` | 1 | 18 | 0.1% | 17804–17821 |
| `managed_…` | 1 | 17 | 0.1% | 23431–23447 |
| `rebase_…` | 1 | 17 | 0.1% | 11894–11910 |
| `accept_…` | 1 | 15 | 0.1% | 14154–14168 |
| `stop_…` | 3 | 15 | 0.1% | 9151–11529 |
| `flat_…` | 1 | 14 | 0.1% | 23074–23087 |
| `normalized_…` | 2 | 14 | 0.1% | 13158–13355 |
| `enqueue_…` | 1 | 13 | 0.0% | 8953–8965 |
| `keystroke_…` | 1 | 13 | 0.0% | 16708–16720 |
| `mark_…` | 2 | 12 | 0.0% | 22636–22720 |
| `invalidate_…` | 1 | 11 | 0.0% | 14127–14137 |
| `is_…` | 1 | 10 | 0.0% | 14210–14219 |
| `leave_…` | 1 | 10 | 0.0% | 14613–14622 |
| `release_…` | 1 | 10 | 0.0% | 13595–13604 |
| `context_…` | 1 | 9 | 0.0% | 22374–22382 |
| `formatting_…` | 1 | 9 | 0.0% | 21577–21585 |
| `pause_…` | 1 | 9 | 0.0% | 7914–7922 |
| `prune_…` | 1 | 9 | 0.0% | 22594–22602 |
| `font_…` | 1 | 8 | 0.0% | 32042–32049 |
| `insert_…` | 1 | 8 | 0.0% | 16083–16090 |
| `file_…` | 1 | 7 | 0.0% | 8501–8507 |
| `minimize_…` | 1 | 7 | 0.0% | 8101–8107 |
| `caret_…` | 1 | 6 | 0.0% | 15820–15825 |
| `activity_…` | 1 | 5 | 0.0% | 24936–24940 |

**Name-prefix regions of `impl SettingsWindow`** — the first `snake_case` word of each method name.
A cheap view of the themes the impl mixes; a prefix with many methods and many lines is
a module waiting to be extracted. Percentages are of the impl's method lines, not of its
whole span.

| Prefix | Methods | Lines | % of methods | Span |
| --- | ---: | ---: | ---: | --- |
| `section_…` | 1 | 878 | 40.1% | 4203–5080 |
| `theme_…` | 3 | 272 | 12.4% | 3928–4201 |
| `render_…` | 1 | 144 | 6.6% | 3601–3744 |
| `set_…` | 3 | 128 | 5.9% | 3238–3543 |
| `install_…` | 2 | 105 | 4.8% | 3085–3362 |
| `font_…` | 3 | 98 | 4.5% | 3519–3926 |
| `new_…` | 1 | 67 | 3.1% | 2856–2922 |
| `apply_…` | 2 | 62 | 2.8% | 2924–3578 |
| `clear_…` | 2 | 56 | 2.6% | 3210–3308 |
| `configure_…` | 1 | 41 | 1.9% | 3168–3208 |
| `preview_…` | 3 | 38 | 1.7% | 2983–3022 |
| `setting_…` | 1 | 34 | 1.6% | 3773–3806 |
| `cycle_…` | 1 | 32 | 1.5% | 3468–3499 |
| `uninstall_…` | 1 | 31 | 1.4% | 3436–3466 |
| `nav_…` | 1 | 27 | 1.2% | 3808–3834 |
| `control_…` | 1 | 26 | 1.2% | 3746–3771 |
| `commit_…` | 1 | 25 | 1.1% | 3024–3048 |
| `reload_…` | 1 | 24 | 1.1% | 3060–3083 |
| `remember_…` | 1 | 20 | 0.9% | 3580–3599 |
| `adjust_…` | 1 | 17 | 0.8% | 3501–3517 |
| `run_…` | 1 | 16 | 0.7% | 3151–3166 |
| `reset_…` | 2 | 13 | 0.6% | 3554–3567 |
| `publish_…` | 1 | 12 | 0.5% | 3138–3149 |
| `cancel_…` | 1 | 9 | 0.4% | 3050–3058 |
| `default_…` | 1 | 8 | 0.4% | 3545–3552 |
| `begin_…` | 1 | 5 | 0.2% | 2977–2981 |

<a id="f0-docs"></a>

### Documentation coverage

412 / 1261 (32.7%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 242 | 115 | 47.5% | 813 |
| method | 777 | 217 | 27.9% | 1473 |
| struct | 60 | 15 | 25.0% | 90 |
| enum | 17 | 3 | 17.6% | 17 |
| type alias | 2 | 2 | 100.0% | 12 |
| impl | 16 | 0 | 0.0% | 0 |
| trait impl | 9 | 0 | 0.0% | 0 |
| const | 135 | 60 | 44.4% | 279 |
| mod | 3 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 9 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 1896–1904 | pub | struct | `LandingWindow` | — |
| 1907–1921 | pub | method | `new` | `impl LandingWindow` |
| 1923–1942 | pub | method | `for_vault_manager` | `impl LandingWindow` |
| 1944–1963 | pub | method | `with_error` | `impl LandingWindow` |
| 2856–2922 | pub | method | `new` | `impl SettingsWindow` |
| 3050–3058 | pub | method | `cancel_theme_preview` | `impl SettingsWindow` |
| 6433–6825 | pub | struct | `WorkspaceWindow` | — |
| 6839–7234 | pub | method | `new` | `impl WorkspaceWindow` |
| 38852–38871 | pub(crate) | fn | `utf8_offset_for_utf16_in_str` | — |

**Undocumented methods of `impl WorkspaceWindow`** — 461 of 669 methods

<details><summary>Show</summary>

| Lines | Len | Name |
|---|---:|---|
| 6839–7234 | 396 | `new` |
| 7236–7555 | 320 | `tick` |
| 7557–7560 | 4 | `reset_caret_blink` |
| 7562–7567 | 6 | `show_notice` |
| 7620–7641 | 22 | `plugin_tts_backend` |
| 7643–7656 | 14 | `read_aloud_backend_from_settings` |
| 7658–7678 | 21 | `select_read_aloud_provider` |
| 7680–7705 | 26 | `cycle_read_aloud_provider` |
| 7707–7722 | 16 | `cycle_read_aloud_voice` |
| 7724–7739 | 16 | `cycle_read_aloud_model` |
| 7741–7746 | 6 | `adjust_read_aloud_speed` |
| 7748–7761 | 14 | `cycle_read_aloud_style` |
| 7763–7776 | 14 | `cycle_read_aloud_request_mode` |
| 7778–7789 | 12 | `adjust_read_aloud_chunk_target` |
| 7803–7826 | 24 | `set_read_aloud_follow` |
| 7828–7847 | 20 | `disable_read_aloud_follow_for_manual_scroll` |
| 8077–8082 | 6 | `open_read_aloud_panel` |
| 8084–8088 | 5 | `toggle_read_aloud_panel` |
| 8090–8099 | 10 | `close_read_aloud_panel` |
| 8101–8107 | 7 | `minimize_read_aloud_panel` |
| 8109–8119 | 11 | `jump_to_current_read_aloud_chunk` |
| 8121–8126 | 6 | `open_read_aloud_settings` |
| 8128–8131 | 4 | `close_read_aloud_settings` |
| 8133–8154 | 22 | `configure_read_aloud_plugin` |
| 8156–8173 | 18 | `read_aloud_status_label` |
| 8175–8243 | 69 | `read_aloud_buffer_debug_line` |
| 8245–8254 | 10 | `read_aloud_buffer_state_color` |
| 8256–8265 | 10 | `read_aloud_segment_state_color` |
| 8267–8295 | 29 | `read_aloud_timeline_bucket_color` |
| 8297–8347 | 51 | `read_aloud_recording_debug_line` |
| 8349–8366 | 18 | `start_read_aloud_plan` |
| 8368–8394 | 27 | `approve_pending_tts_consent` |
| 8396–8399 | 4 | `cancel_pending_tts_consent` |
| 8401–8447 | 47 | `ensure_current_read_aloud_visible` |
| 8603–8615 | 13 | `queue_read_aloud_window` |
| 8617–8641 | 25 | `prefetch_read_aloud_following` |
| 8643–8698 | 56 | `dispatch_read_aloud_segment` |
| 8810–8887 | 78 | `toggle_read_aloud` |
| 8889–8933 | 45 | `build_read_aloud_recording_request` |
| 8935–8940 | 6 | `start_read_aloud_render_job` |

</details>

_Showing 40 of 461 — raise `--max-rows` for the rest._

**Undocumented methods of `impl SettingsWindow`** — 38 of 38 methods

<details><summary>Show</summary>

| Lines | Len | Name |
|---|---:|---|
| 2856–2922 | 67 | `new` |
| 2924–2975 | 52 | `apply_to_workspace` |
| 2977–2981 | 5 | `begin_theme_preview` |
| 2983–2996 | 14 | `preview_theme_mode` |
| 2998–3014 | 17 | `preview_theme_variant` |
| 3016–3022 | 7 | `preview_default_theme` |
| 3024–3048 | 25 | `commit_theme_preview` |
| 3050–3058 | 9 | `cancel_theme_preview` |
| 3060–3083 | 24 | `reload_themes` |
| 3085–3136 | 52 | `install_local_theme` |
| 3138–3149 | 12 | `publish_plugin_catalog` |
| 3151–3166 | 16 | `run_plugin_command_from_settings` |
| 3168–3208 | 41 | `configure_read_aloud_from_settings` |
| 3210–3236 | 27 | `clear_read_aloud_consent_for_plugin` |
| 3238–3278 | 41 | `set_plugin_secret_from_clipboard` |
| 3280–3308 | 29 | `clear_plugin_secret` |
| 3310–3362 | 53 | `install_local_plugin` |
| 3364–3434 | 71 | `set_plugin_enabled` |
| 3436–3466 | 31 | `uninstall_plugin` |
| 3468–3499 | 32 | `cycle_font` |
| 3501–3517 | 17 | `adjust_font` |
| 3519–3526 | 8 | `font_family_for_target` |
| 3528–3543 | 16 | `set_font_family` |
| 3545–3552 | 8 | `default_font_family` |
| 3554–3556 | 3 | `reset_font_family` |
| 3558–3567 | 10 | `reset_font_size` |
| 3569–3578 | 10 | `apply_editor_font_preset` |
| 3580–3599 | 20 | `remember_section` |
| 3601–3744 | 144 | `render_standalone_font_picker` |
| 3746–3771 | 26 | `control_button` |
| 3773–3806 | 34 | `setting_row` |
| 3808–3834 | 27 | `nav_item` |
| 3836–3888 | 53 | `font_control` |
| 3890–3926 | 37 | `font_size_control` |
| 3928–3953 | 26 | `theme_mode_button` |
| 3955–4044 | 90 | `theme_variant_card` |
| 4046–4201 | 156 | `theme_controls` |
| 4203–5080 | 878 | `section_content` |

</details>

<a id="f0-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

| Lines | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- |
| 1896–1904 | struct | `LandingWindow` | `struct LandingWindow` | — |
| 1907–1921 | method | `new` | `pub fn new(settings: AppSettings, diagnostics: bool, window: &Window) -> Self` | — |
| 1923–1942 | method | `for_vault_manager` | `pub fn for_vault_manager(settings: AppSettings, diagnostics: bool, target_workspace: AnyWindowHandle, window: &Window)…` | — |
| 1944–1963 | method | `with_error` | `pub fn with_error(settings: AppSettings, diagnostics: bool, error: String, window: &Window) -> Self` | — |
| 2778–2798 | struct | `SettingsWindow` | `struct SettingsWindow` | Standalone settings root. Settings keep their own presentation state, while every mutatio… |
| 2856–2922 | method | `new` | `pub fn new(settings: AppSettings, tree_sort: TreeSortMode, available_fonts: Vec<String>, target_workspace: AnyWindowHan…` | — |
| 3050–3058 | method | `cancel_theme_preview` | `pub fn cancel_theme_preview(&mut self, cx: &mut Context<Self>)` | — |
| 6433–6825 | struct | `WorkspaceWindow` | `struct WorkspaceWindow` | — |
| 6839–7234 | method | `new` | `pub fn new(init: WorkspaceInit, app: AppModel, window: &mut Window, cx: &mut Context<Self>) -> Self` | — |

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 38529–38543 | pub(crate) | fn | `word_range_utf16` | `pub(crate) fn word_range_utf16(value: &str, caret_utf16: usize) -> Range<usize>` |
| 38852–38871 | pub(crate) | fn | `utf8_offset_for_utf16_in_str` | `pub(crate) fn utf8_offset_for_utf16_in_str(text: &str, utf16: usize, prefer_after: bool) -> usize` |

<a id="f0-imports"></a>

### Imports

11 `use` declaration(s) expanding to 353 imported path(s), from 7 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `async_channel` | external | 2 | 83–83 |
| `crate` | internal | 158 | 1–4 |
| `gpui` | external | 58 | 84–84 |
| `inkvault_core` | external | 106 | 94–41497 |
| `inkvault_search_index` | external | 12 | 137–137 |
| `std` | std | 14 | 142–142 |
| `super` | internal | 3 | 39558–41496 |

<details><summary>Every imported path</summary>

**`async_channel`** — external

- L83 — `async_channel::Receiver`
- L83 — `async_channel::Sender`

**`crate`** — internal

- L1 — `crate::platform::media_session::MediaSession`
- L1 — `crate::platform::media_session::MediaSessionEvent`
- L1 — `crate::platform::media_session::MediaSessionMetadata`
- L1 — `crate::platform::media_session::MediaSessionPlayback`
- L4 — `crate::app_events::AppEvent`
- L4 — `crate::bootstrap::self`
- L4 — `crate::bootstrap::WorkspaceInit`
- L4 — `crate::commands::*`
- L4 — `crate::find_in_file::FindRequest`
- L4 — `crate::find_in_file::FindResult`
- L4 — `crate::find_in_file::FindWorker`
- L4 — `crate::find_in_file::replacement_edits`
- L4 — `crate::font_catalog::FontCatalogWorker`
- L4 — `crate::font_catalog::with_recommended_fonts`
- L4 — `crate::git::GitRepoState`
- L4 — `crate::git::GitRequest`
- L4 — `crate::git::GitResult`
- L4 — `crate::git::GitWorker`
- L4 — `crate::inline_image::InlineImageCache`
- L4 — `crate::inline_image::InlineImageOwner`
- L4 — `crate::inline_image::InlineImageRequest`
- L4 — `crate::inline_image::InlineImageState`
- L4 — `crate::inline_image::InlineImageWorker`
- L4 — `crate::inline_image::supported_data_image_target`
- L4 — `crate::minimap::MinimapRequest`
- L4 — `crate::minimap::MinimapSnapshot`
- L4 — `crate::minimap::MinimapWorker`
- L4 — `crate::models::ActiveGitFileStatus`
- L4 — `crate::models::AppModel`
- L4 — `crate::models::EditScrollAnchor`
- L4 — `crate::models::EditorViewState`
- L4 — `crate::models::FindBarWidth`
- L4 — `crate::models::FindField`
- L4 — `crate::models::FindOptions`
- L4 — `crate::models::FindRevealAnchor`
- L4 — `crate::models::FindState`
- L4 — `crate::models::GitUiState`
- L4 — `crate::models::HistoricalPreview`
- L4 — `crate::models::PendingGitCommit`
- L4 — `crate::models::PendingSearchJump`
- L4 — `crate::models::SPOTLIGHT_FIELD_ANCHOR`
- L4 — `crate::models::SearchMode`
- L4 — `crate::models::SearchResultRow`
- L4 — `crate::models::SearchResultRowKind`
- L4 — `crate::models::SearchState`
- L4 — `crate::models::TabId`
- L4 — `crate::models::VaultModel`
- L4 — `crate::models::WorkspaceBlockTarget`
- L4 — `crate::models::spotlight_results_surface_height`
- L4 — `crate::platform::paths::move_prompt_options`
- L4 — `crate::platform::paths::plugin_prompt_options`
- L4 — `crate::platform::paths::theme_prompt_options`
- L4 — `crate::platform::paths::vault_prompt_options`
- L4 — `crate::plugins::PluginCatalog`
- L4 — `crate::plugins::PluginRunRequest`
- L4 — `crate::plugins::PluginRunResult`
- L4 — `crate::plugins::PluginStore`
- L4 — `crate::plugins::PluginWorker`
- L4 — `crate::plugins::TransformInvocation`
- L4 — `crate::plugins::TransformPlan`
- L4 — `crate::plugins::read_aloud::BufferItemState`
- L4 — `crate::plugins::read_aloud::PlaybackStatus`
- L4 — `crate::plugins::read_aloud::READ_ALOUD_BASE_PREFETCH_AHEAD`
- L4 — `crate::plugins::read_aloud::READ_ALOUD_SLOW_PREFETCH_AHEAD`
- L4 — `crate::plugins::read_aloud::ReadAloudRecorder`
- L4 — `crate::plugins::read_aloud::ReadAloudState`
- L4 — `crate::plugins::read_aloud::ReadAloudWorker`
- L4 — `crate::plugins::read_aloud::RecordingRequest`
- L4 — `crate::plugins::read_aloud::RecordingState`
- L4 — `crate::plugins::read_aloud::RecordingStatus`
- L4 — `crate::plugins::read_aloud::SpeakEventKind`
- L4 — `crate::plugins::read_aloud::SpeakRequest`
- L4 — `crate::plugins::read_aloud::SpeechBackend`
- L4 — `crate::plugins::tts_host::self`
- L4 — `crate::plugins::tts_host::PluginTtsBackend`
- L4 — `crate::render_telemetry::self`
- L4 — `crate::render_telemetry::Counter`
- L4 — `crate::render_telemetry::Stage`
- L4 — `crate::rich_clipboard`
- L4 — `crate::search_highlight::SearchHighlightRequest`
- L4 — `crate::search_highlight::SearchHighlightResult`
- L4 — `crate::search_highlight::SearchHighlightWorker`
- L4 — `crate::spellcheck::SpellSuggestionRequest`
- L4 — `crate::spellcheck::SpellSuggestionResult`
- L4 — `crate::spellcheck::SpellcheckRequest`
- L4 — `crate::spellcheck::SpellcheckResult`
- L4 — `crate::spellcheck::SpellcheckWorker`
- L4 — `crate::spotlight::commands::SpotlightCommandAction`
- L4 — `crate::spotlight::commands::SpotlightCommandMatch`
- L4 — `crate::spotlight::frecency`
- L4 — `crate::spotlight::model::SpotlightItem`
- L4 — `crate::spotlight::model::SpotlightScope`
- L4 — `crate::spotlight::model::SpotlightScopeKind`
- L4 — `crate::theme`
- L4 — `crate::ui::conflict_banner::CONFLICT_COPY`
- L4 — `crate::ui::editor::EDITOR_BLANK_LINE_HEIGHT`
- L4 — `crate::ui::editor::EDITOR_BOTTOM_PADDING`
- L4 — `crate::ui::editor::EDITOR_FALLBACK_CH_EM`
- L4 — `crate::ui::editor::EDITOR_HIDDEN_LINE_HEIGHT`
- L4 — `crate::ui::editor::EDITOR_HORIZONTAL_PADDING`
- L4 — `crate::ui::editor::EDITOR_READABLE_COLUMNS`
- L4 — `crate::ui::editor::EDITOR_TOP_PADDING`
- L4 — `crate::ui::editor::readable_content_width`
- L4 — `crate::ui::editor_block`
- L4 — `crate::ui::file_tree::VisibleTreeRow`
- L4 — `crate::ui::file_tree::flat_files_with_manual_order`
- L4 — `crate::ui::file_tree::matching_rows_with_manual_order`
- L4 — `crate::ui::file_tree::move_manual_path_before`
- L4 — `crate::ui::file_tree::ordered_flat_file_paths`
- L4 — `crate::ui::file_tree::ordered_paths`
- L4 — `crate::ui::file_tree::visible_rows_with_manual_order`
- L4 — `crate::ui::filter_field::FilterField`
- L4 — `crate::ui::filter_field::FilterTarget`
- L4 — `crate::ui::icons`
- L4 — `crate::ui::quick_open::MAX_VISIBLE_RESULTS`
- L4 — `crate::ui::quick_open::MODAL_WIDTH`
- L4 — `crate::ui::right_pane::self`
- L4 — `crate::ui::right_pane::RightPaneContent`
- L4 — `crate::ui::search_panel::SEARCH_INPUT_HEIGHT`
- L4 — `crate::ui::search_panel::SEARCH_RESULT_HEIGHT`
- L4 — `crate::ui::search_panel::result_file_name`
- L4 — `crate::ui::search_panel::search_preview_excerpt`
- L4 — `crate::ui::search_panel::single_line_snippet`
- L4 — `crate::ui::search_panel::snippet_highlights`
- L4 — `crate::ui::shell::ACCENT`
- L4 — `crate::ui::shell::ACTIVE_SEARCH_MATCH_BG`
- L4 — `crate::ui::shell::BG_CODE`
- L4 — `crate::ui::shell::BG_EDITOR`
- L4 — `crate::ui::shell::BG_HOVER`
- L4 — `crate::ui::shell::BG_ROOT`
- L4 — `crate::ui::shell::BG_SELECTED`
- L4 — `crate::ui::shell::BG_SIDEBAR`
- L4 — `crate::ui::shell::BG_TAB`
- L4 — `crate::ui::shell::BG_TAB_ACTIVE`
- L4 — `crate::ui::shell::BG_TAB_BAR`
- L4 — `crate::ui::shell::BG_TAB_INACTIVE`
- L4 — `crate::ui::shell::BORDER`
- L4 — `crate::ui::shell::CODE`
- L4 — `crate::ui::shell::EDITOR_SELECTION_BG`
- L4 — `crate::ui::shell::ERROR`
- L4 — `crate::ui::shell::ICON`
- L4 — `crate::ui::shell::ICON_MUTED`
- L4 — `crate::ui::shell::LINK`
- L4 — `crate::ui::shell::READ_ALOUD_LINE_BG`
- L4 — `crate::ui::shell::SCROLLBAR_THUMB`
- L4 — `crate::ui::shell::SEARCH_MATCH_BG`
- L4 — `crate::ui::shell::SEARCH_MATCH_OUTLINE`
- L4 — `crate::ui::shell::SUCCESS`
- L4 — `crate::ui::shell::TEXT`
- L4 — `crate::ui::shell::TEXT_CHROME`
- L4 — `crate::ui::shell::TEXT_MUTED`
- L4 — `crate::ui::shell::UI_FONT_FAMILY`
- L4 — `crate::ui::shell::WARNING`
- L4 — `crate::ui::sidebar::FLAT_TWO_LINE_ROW_HEIGHT`
- L4 — `crate::ui::sidebar::SIDEBAR_TOOLBAR_HEIGHT`
- L4 — `crate::ui::sidebar::TREE_ROW_HEIGHT`
- L4 — `crate::ui::status_bar::save_label`
- L4 — `crate::ui::tab_bar::tab_label`

**`gpui`** — external

- L84 — `gpui::AnyElement`
- L84 — `gpui::AnyWindowHandle`
- L84 — `gpui::App`
- L84 — `gpui::AppContext`
- L84 — `gpui::BorderStyle`
- L84 — `gpui::Bounds`
- L84 — `gpui::ClipboardItem`
- L84 — `gpui::Context`
- L84 — `gpui::Corners`
- L84 — `gpui::CursorStyle`
- L84 — `gpui::DefiniteLength`
- L84 — `gpui::Edges`
- L84 — `gpui::ElementInputHandler`
- L84 — `gpui::Entity`
- L84 — `gpui::EntityInputHandler`
- L84 — `gpui::FocusHandle`
- L84 — `gpui::Focusable`
- L84 — `gpui::FontWeight`
- L84 — `gpui::HighlightStyle`
- L84 — `gpui::Hsla`
- L84 — `gpui::KeyDownEvent`
- L84 — `gpui::ListAlignment`
- L84 — `gpui::ListOffset`
- L84 — `gpui::ListScrollEvent`
- L84 — `gpui::ListState`
- L84 — `gpui::MouseButton`
- L84 — `gpui::MouseDownEvent`
- L84 — `gpui::MouseMoveEvent`
- L84 — `gpui::MouseUpEvent`
- L84 — `gpui::Pixels`
- L84 — `gpui::Point`
- L84 — `gpui::Render`
- L84 — `gpui::Rgba`
- L84 — `gpui::ScrollWheelEvent`
- L84 — `gpui::ShapedLine`
- L84 — `gpui::SharedString`
- L84 — `gpui::StatefulInteractiveElement`
- L84 — `gpui::StyledText`
- L84 — `gpui::TextAlign`
- L84 — `gpui::TextLayout`
- L84 — `gpui::TextRun`
- L84 — `gpui::Timer`
- L84 — `gpui::UTF16Selection`
- L84 — `gpui::WeakEntity`
- L84 — `gpui::Window`
- L84 — `gpui::WindowControlArea`
- L84 — `gpui::canvas`
- L84 — `gpui::div`
- L84 — `gpui::fill`
- L84 — `gpui::font`
- L84 — `gpui::img`
- L84 — `gpui::list`
- L84 — `gpui::outline`
- L84 — `gpui::prelude::*`
- L84 — `gpui::px`
- L84 — `gpui::relative`
- L84 — `gpui::rems`
- L84 — `gpui::size`

**`inkvault_core`** — external

- L94 — `inkvault_core::DocumentId`
- L94 — `inkvault_core::FileId`
- L94 — `inkvault_core::Revision`
- L94 — `inkvault_core::SourceOffset`
- L94 — `inkvault_core::Utf16Offset`
- L94 — `inkvault_core::VaultRelativePath`
- L94 — `inkvault_core::display_map::CodeBlockPart`
- L94 — `inkvault_core::display_map::DisplayMap`
- L94 — `inkvault_core::display_map::MarkdownTableAlignment`
- L94 — `inkvault_core::display_map::MarkdownTableColumns`
- L94 — `inkvault_core::display_map::MarkdownTableRowKind`
- L94 — `inkvault_core::display_map::VisualBlock`
- L94 — `inkvault_core::display_map::distribute_table_column_widths`
- L94 — `inkvault_core::display_map::inline_reveal_spans_at`
- L94 — `inkvault_core::display_map::visible_byte_to_source`
- L94 — `inkvault_core::document::CoordinateMapper`
- L94 — `inkvault_core::document::Document`
- L94 — `inkvault_core::document::EditOutcome`
- L94 — `inkvault_core::document::EditorAdapter`
- L94 — `inkvault_core::document::SourceTextEdit`
- L94 — `inkvault_core::document::encode_utf8`
- L94 — `inkvault_core::document::load_note_file`
- L94 — `inkvault_core::external_workspace::DocumentLanguage`
- L94 — `inkvault_core::external_workspace::ExternalEntry`
- L94 — `inkvault_core::external_workspace::ExternalFileStatus`
- L94 — `inkvault_core::external_workspace::ExternalWorkspaceSession`
- L94 — `inkvault_core::external_workspace::create_unsourced_mirror_entry`
- L94 — `inkvault_core::external_workspace::discard_external_entry`
- L94 — `inkvault_core::external_workspace::display_name_from_source`
- L94 — `inkvault_core::external_workspace::export_external_entry`
- L94 — `inkvault_core::external_workspace::export_external_entry_to`
- L94 — `inkvault_core::external_workspace::external_workspace_root`
- L94 — `inkvault_core::external_workspace::prepare_external_workspace`
- L94 — `inkvault_core::external_workspace::remove_external_entry_if_safe`
- L94 — `inkvault_core::external_workspace::reobserve_external_existence`
- L94 — `inkvault_core::external_workspace::save_external_session`
- L94 — `inkvault_core::links::LinkResolution`
- L94 — `inkvault_core::links::external_link_at`
- L94 — `inkvault_core::links::internal_link_at`
- L94 — `inkvault_core::links::resolve_wikilink`
- L94 — `inkvault_core::markdown::OutlineHeading`
- L94 — `inkvault_core::markdown::active_outline_index`
- L94 — `inkvault_core::markdown::source_line_index_at`
- L94 — `inkvault_core::quick_open::PathItem`
- L94 — `inkvault_core::quick_open::PathItemKind`
- L94 — `inkvault_core::save::ConflictObservation`
- L94 — `inkvault_core::save::ConflictToken`
- L94 — `inkvault_core::save::ContentFingerprint`
- L94 — `inkvault_core::save::SaveBase`
- L94 — `inkvault_core::save::SaveFailure`
- L94 — `inkvault_core::save::SaveIntent`
- L94 — `inkvault_core::save::SaveRequest`
- L94 — `inkvault_core::save::SaveResult`
- L94 — `inkvault_core::save::SaveState`
- L94 — `inkvault_core::save::SaveWorker`
- L94 — `inkvault_core::save::worker::write_copy_atomic`
- L94 — `inkvault_core::session::AppSettings`
- L94 — `inkvault_core::session::DEFAULT_CODE_FONT_FAMILY`
- L94 — `inkvault_core::session::DEFAULT_EDITOR_FONT_FAMILY`
- L94 — `inkvault_core::session::DEFAULT_EDITOR_FONT_SIZE`
- L94 — `inkvault_core::session::DEFAULT_TREE_FONT_FAMILY`
- L94 — `inkvault_core::session::DEFAULT_TREE_FONT_SIZE`
- L94 — `inkvault_core::session::DEFAULT_UI_FONT_FAMILY`
- L94 — `inkvault_core::session::DEFAULT_UI_FONT_SIZE`
- L94 — `inkvault_core::session::MINIMAP_WIDTH_MAX`
- L94 — `inkvault_core::session::MINIMAP_WIDTH_MIN`
- L94 — `inkvault_core::session::MINIMAP_WIDTH_STEP`
- L94 — `inkvault_core::session::MinimapMode`
- L94 — `inkvault_core::session::RightPaneMode`
- L94 — `inkvault_core::session::SIDEBAR_DEFAULT_WIDTH`
- L94 — `inkvault_core::session::SIDEBAR_MAX_WIDTH`
- L94 — `inkvault_core::session::SIDEBAR_MIN_WIDTH`
- L94 — `inkvault_core::session::SettingsSectionPreference`
- L94 — `inkvault_core::session::ThemeModePreference`
- L94 — `inkvault_core::session::ThemeSelection`
- L94 — `inkvault_core::session::TreeSortMode`
- L94 — `inkvault_core::session::UI_ZOOM_MAX`
- L94 — `inkvault_core::session::UI_ZOOM_MIN`
- L94 — `inkvault_core::session::VaultSession`
- L94 — `inkvault_core::session::next_read_aloud_style`
- L94 — `inkvault_core::session::read_aloud_style_label`
- L94 — `inkvault_core::session::save_settings`
- L94 — `inkvault_core::session::save_vault_session`
- L94 — `inkvault_core::speech::SpeechChunkPolicy`
- L94 — `inkvault_core::speech::build_speech_plan_with_policy`
- L94 — `inkvault_core::vault::TreeLabelColor`
- L94 — `inkvault_core::vault::VaultDecorations`
- L94 — `inkvault_core::vault::VaultDelta`
- L94 — `inkvault_core::vault::VaultMetadata`
- L94 — `inkvault_core::vault::VaultNode`
- L94 — `inkvault_core::vault::VaultNodeKind`
- L94 — `inkvault_core::vault::VaultPresentationSettings`
- L94 — `inkvault_core::vault::VaultTreeSnapshot`
- L94 — `inkvault_core::vault::VaultWatcher`
- L94 — `inkvault_core::vault::create_folder`
- L94 — `inkvault_core::vault::create_note`
- L94 — `inkvault_core::vault::full_reconcile`
- L94 — `inkvault_core::vault::full_reconcile_after_rename`
- L94 — `inkvault_core::vault::move_to`
- L94 — `inkvault_core::vault::move_to_trash`
- L94 — `inkvault_core::vault::reconcile_snapshot_after_known_rename`
- L94 — `inkvault_core::vault::rename`
- L94 — `inkvault_core::vault::save_metadata`
- L94 — `inkvault_core::vault::save_vault_decorations`
- L94 — `inkvault_core::vault::validate_rename_stem`
- L41497 — `inkvault_core::vault::model::FileObservation`

**`inkvault_search_index`** — external

- L137 — `inkvault_search_index::IndexCommand`
- L137 — `inkvault_search_index::IndexDocument`
- L137 — `inkvault_search_index::IndexExpectedDocument`
- L137 — `inkvault_search_index::IndexWriter`
- L137 — `inkvault_search_index::QueryInterpretationKind`
- L137 — `inkvault_search_index::SearchRequest`
- L137 — `inkvault_search_index::SearchScope`
- L137 — `inkvault_search_index::SearchWorker`
- L137 — `inkvault_search_index::SearchWorkerResult`
- L137 — `inkvault_search_index::keyboard_layout_alternative`
- L137 — `inkvault_search_index::query::locate_current_match`
- L137 — `inkvault_search_index::title_from_source`

**`std`** — std

- L142 — `std::cell::Cell`
- L142 — `std::cell::RefCell`
- L142 — `std::collections::HashMap`
- L142 — `std::collections::HashSet`
- L142 — `std::collections::VecDeque`
- L142 — `std::ops::Range`
- L142 — `std::path::PathBuf`
- L142 — `std::rc::Rc`
- L142 — `std::sync::Arc`
- L142 — `std::thread`
- L142 — `std::time::Duration`
- L142 — `std::time::Instant`
- L142 — `std::time::SystemTime`
- L142 — `std::time::UNIX_EPOCH`

**`super`** — internal

- L39558 — `super::*`
- L41330 — `super::*`
- L41496 — `super::*`

</details>

<a id="f0-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

352 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 343 are inside tests, 9 in production code.

| Line | Macro | Scope | In |
| --- | --- | --- | --- |
| 1201 | `debug_assert_eq!` | production | `selection_highlight_halves` |
| 1210 | `debug_assert_eq!` | production | `selection_highlight_halves` |
| 12864 | `unreachable!` | production | `impl WorkspaceWindow::spawn_file_operation` |
| 14647 | `unreachable!` | production | `impl WorkspaceWindow::execute_spotlight_command` |
| 14882 | `unreachable!` | production | `impl WorkspaceWindow::maybe_dispatch_search` |
| 39563 | `assert_eq!` | test | `tests::find_counter_reads_as_a_sentence_and_clamps_a_stale_index` |
| 39564 | `assert_eq!` | test | `tests::find_counter_reads_as_a_sentence_and_clamps_a_stale_index` |
| 39566 | `assert_eq!` | test | `tests::find_counter_reads_as_a_sentence_and_clamps_a_stale_index` |
| 39568 | `assert_eq!` | test | `tests::find_counter_reads_as_a_sentence_and_clamps_a_stale_index` |
| 39570 | `assert_eq!` | test | `tests::find_counter_reads_as_a_sentence_and_clamps_a_stale_index` |
| 39572 | `assert!` | test | `tests::find_counter_reads_as_a_sentence_and_clamps_a_stale_index` |
| 39584 | `assert!` | test | `tests::a_page_step_is_one_viewport_less_the_overlap` |
| 39592 | `assert!` | test | `tests::a_page_step_is_one_viewport_less_the_overlap` |
| 39593 | `assert!` | test | `tests::a_page_step_is_one_viewport_less_the_overlap` |
| 39597 | `assert_eq!` | test | `tests::a_page_step_is_one_viewport_less_the_overlap` |
| 39598 | `assert_eq!` | test | `tests::a_page_step_is_one_viewport_less_the_overlap` |
| 39726 | `panic!` | test | `tests::five_pages_down_and_five_pages_back_return_to_the_origin` |
| 39728 | `assert!` | test | `tests::five_pages_down_and_five_pages_back_return_to_the_origin` |
| 39737 | `assert!` | test | `tests::five_pages_down_and_five_pages_back_return_to_the_origin` |
| 39747 | `assert_eq!` | test | `tests::five_pages_down_and_five_pages_back_return_to_the_origin` |
| 39748 | `assert!` | test | `tests::five_pages_down_and_five_pages_back_return_to_the_origin` |
| 39772 | `panic!` | test | `tests::every_page_keeps_the_same_overlap` |
| 39775 | `assert!` | test | `tests::every_page_keeps_the_same_overlap` |
| 39811 | `panic!` | test | `tests::a_page_step_is_the_same_distance_however_old_the_frame_is` |
| 39812 | `assert!` | test | `tests::a_page_step_is_the_same_distance_however_old_the_frame_is` |
| 39825 | `assert!` | test | `tests::a_page_step_is_the_same_distance_however_old_the_frame_is` |
| 39848 | `assert_eq!` | test | `tests::a_page_target_lands_inside_the_block_that_contains_it` |
| 39849 | `assert!` | test | `tests::a_page_target_lands_inside_the_block_that_contains_it` |
| 39852 | `assert_eq!` | test | `tests::a_page_target_lands_inside_the_block_that_contains_it` |
| 39853 | `assert!` | test | `tests::a_page_target_lands_inside_the_block_that_contains_it` |
| 39856 | `assert!` | test | `tests::a_page_target_lands_inside_the_block_that_contains_it` |
| 39857 | `assert!` | test | `tests::a_page_target_lands_inside_the_block_that_contains_it` |
| 39861 | `assert_eq!` | test | `tests::a_page_target_lands_inside_the_block_that_contains_it` |
| 39862 | `assert!` | test | `tests::a_page_target_lands_inside_the_block_that_contains_it` |
| 39863 | `assert!` | test | `tests::a_page_target_lands_inside_the_block_that_contains_it` |
| 39871 | `assert!` | test | `tests::a_page_target_lands_inside_the_block_that_contains_it` |
| 39882 | `assert!` | test | `tests::two_page_offsets_are_the_same_only_within_a_sub_pixel` |
| 39883 | `assert!` | test | `tests::two_page_offsets_are_the_same_only_within_a_sub_pixel` |
| 39885 | `assert!` | test | `tests::two_page_offsets_are_the_same_only_within_a_sub_pixel` |
| 39942 | `assert!` | production | `tests::assert_page_turn_is_one_motion` |

_Showing 40 of 352 — raise `--max-rows` for the rest._

<a id="f0-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 1352 | 3.2% |
| Comment | 5060 | 12.1% |
| Code | 35535 | 84.7% |
| Total | 41947 | 100% |

- Inside a top-level item (attributes and doc comments included): **41625** (99.2%)
- Outside every top-level item: **322** — 285 blank, 37 comment, 0 code

**`//` comments directly above an item** — 8 block(s). Only `///` becomes a doc
attribute, so the AST does not see these and a tool that moves the item will leave them
behind. They are the item's de-facto doc comment.

| Lines | Above | Comment |
|---|---|---|
| 158–161 | `CARET_REVEAL_PRECISE_FRAMES` | // Follow-up frames allowed for the pixel-accurate caret reveal that finishes an edit-driven scroll. |
| 169–173 | `EXTERNAL_EXISTENCE_POLL_INTERVAL` | // How often the managed Temporary-files workspace re-checks that its mirrors and their external |
| 175–178 | `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` | // The floor for the same check when it is triggered by the window becoming active. Activation is the |
| 183–188 | `SIDEBAR_RESIZE_GRAB_WIDTH` | // The sidebar's resize grab band. The visible affordance is the 1px sidebar border, but a 1px hit |
| 524–527 | `EDITOR_DRAG_AUTOSCROLL_BAND` | // Drag-selection edge autoscroll. The band is measured inward from the editor viewport edge: a |
| 531–533 | `EDITOR_LIST_OVERDRAW_PX` | // Roughly three editor rows on either side absorb wheel bursts without shaping an extra |
| 535–537 | `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | // Prepared rows are lightweight projection-derived data. Keeping more than the old 512-row |
| 1342–1343 | `civil_from_days` | // Howard Hinnant's civil-from-days transform. Keeping this tiny formatter local avoids pulling a |

**`//` comments that belong to no item** — 1 block(s), the file's own section dividers
and free-floating notes. They are the author's map; comparing them with the one above is
often the fastest way to find a section that has outgrown its comment.

| Lines | Comment |
|---|---|
| 1608–1613 | // GPUI 0.2.2 maps `text_ellipsis()` to its truncating text-overflow path. On macOS |

<a id="f0-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Extract from `impl WorkspaceWindow`.** 669 methods over 27978 lines (66.7% of the file) at 6838–34815. This single block is the largest thing in the file; splitting it is the whole refactor.

2. **Extract from `impl SettingsWindow`.** 38 methods over 2227 lines (5.3% of the file) at 2855–5081. A second, independent extraction target.

3. **The file is too big to navigate.** 41947 lines, 388 top-level items, 1272 items in total. Every edit pays the cost of reading around it. The clusters and prefix regions below say where the seams are.

4. **`render_editor_block` is 937 lines** (37232–38168) with 86 branches. Long and branchy: the body is doing several jobs at once.

5. **`impl SettingsWindow::section_content` is 878 lines** (4203–5080) with 37 branches. Long and branchy: the body is doing several jobs at once.

6. **`impl Render for EditorSurface::render` is 764 lines** (35767–36530) with 31 branches. Long and branchy: the body is doing several jobs at once.

7. **`impl WorkspaceWindow::render_settings_content` is 732 lines** (32374–33105) with 17 branches. Long and branchy: the body is doing several jobs at once.

8. **`impl WorkspaceWindow::render_context_menu` is 670 lines** (33827–34496) with 35 branches. Long and branchy: the body is doing several jobs at once.

9. **9 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f0-docs)

10. **`show_notice` is called from 68 places in this file.** It is an interface whether or not it looks like one — changing its signature touches all of them.

11. **`render_editor_block` nests 16 deep** (37232–38168). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

12. **`impl WorkspaceWindow::render_tree` nests 11 deep** (23562–24084). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

13. **`impl SettingsWindow::section_content` nests 10 deep** (4203–5080). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

14. **`render_editor_block` has 86 branches** (37232–38168). The number of paths through it is what a test has to cover.

15. **`impl WorkspaceWindow::apply_event` has 58 branches** (9654–10108). The number of paths through it is what a test has to cover.

16. **`impl WorkspaceWindow::on_key_down` has 53 branches** (11552–11863). The number of paths through it is what a test has to cover.

17. **10 name(s) are defined more than once in this file.** Every call-graph edge to them is ambiguous; they are also the first thing a reader stumbles on when searching for a name.

18. **Fewer than half of the documentable items are documented** (412 / 1261). In a file this size the doc comment is the only thing that survives a move.

19. **87 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

20. **84 test item(s) cover 2042 lines** (4.9%) against 1019 functions. Check the branchy functions above are the ones covered.

21. **54 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

22. **352 panic-capable site(s)** (`panic!`, `assert*`, `unreachable!`).

<a id="f0-index"></a>

### Index A–Z

Every item, alphabetically. 1272 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `ACTIVITY_RAIL_DRAG_THRESHOLD_PX` | const | 260–260 | 1 | — | — |
| `ACTIVITY_RAIL_INLINE_PLUGIN_MODES` | const | 457–457 | 1 | — | — |
| `ACTIVITY_RAIL_OVERFLOW_COLUMNS` | const | 459–464 | 6 | — | — |
| `ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER` | const | 261–267 | 7 | — | — |
| `AUTOSAVE_DELAY` | const | 154–154 | 1 | — | — |
| `ActivityRailDragState` | struct | 5248–5253 | 6 | — | — |
| `ActivityRailItem` | struct | 5242–5246 | 5 | — | — |
| `ActivityRailPluginEntry` | type alias | 466–471 | 6 | — | — |
| `ActivityRailSection` | enum | 5236–5240 | 5 | — | — |
| `BASE_REM_SIZE` | const | 591–591 | 1 | — | — |
| `CARET_BLINK` | const | 157–157 | 1 | — | — |
| `CARET_ENTER_SCROLL_FRAME` | const | 164–164 | 1 | — | — |
| `CARET_ENTER_SCROLL_FRAMES` | const | 163–163 | 1 | — | — |
| `CARET_REVEAL_PRECISE_FRAMES` | const | 162–162 | 1 | — | — |
| `CODE_COPY_CONFIRMATION_TTL` | const | 6406–6407 | 2 | — | — |
| `CODE_COPY_CONTROL_MIN_WIDTH` | const | 6409–6414 | 6 | — | — |
| `CONTEXT_MENU_SPELLING_ROWS` | const | 2667–2671 | 5 | — | — |
| `CONTEXT_MENU_SPELLING_ROW_IDS` | const | 2673–2681 | 9 | — | — |
| `CodeCopyConfirmation` | struct | 6393–6404 | 12 | — | — |
| `ContextMenuSpelling` | struct | 2650–2665 | 16 | — | — |
| `ContextMenuState` | struct | 2642–2648 | 7 | — | — |
| `ContextMenuTarget` | enum | 2631–2640 | 10 | — | — |
| `ControlTooltip` | struct | 6233–6235 | 3 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_BAND` | const | 528–528 | 1 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_MAX_STEP` | const | 529–529 | 1 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_TICK` | const | 530–530 | 1 | — | — |
| `EDITOR_FONT_SIZE_MAX` | const | 598–598 | 1 | — | — |
| `EDITOR_FONT_SIZE_MIN` | const | 595–597 | 3 | — | — |
| `EDITOR_FONT_SIZE_STEP` | const | 593–594 | 2 | — | — |
| `EDITOR_LIST_OVERDRAW_PX` | const | 534–534 | 1 | — | — |
| `EDITOR_NUMBER_SHAPE_CACHE_LIMIT` | const | 540–540 | 1 | — | — |
| `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | const | 538–538 | 1 | — | — |
| `EDITOR_SCROLL_FALLBACK_ROW_HEIGHT` | const | 523–523 | 1 | — | — |
| `EDITOR_SCROLL_TWEEN_FRAME` | const | 572–572 | 1 | — | — |
| `EDITOR_SCROLL_TWEEN_FRAMES` | const | 562–571 | 10 | — | — |
| `EDITOR_SHAPED_LINE_CACHE_LIMIT` | const | 539–539 | 1 | — | — |
| `EDITOR_TABLE_METRICS_CACHE_LIMIT` | const | 541–543 | 3 | — | — |
| `EDITOR_TOOLBAR_CONTROL_GAP` | const | 279–279 | 1 | — | — |
| `EDITOR_TOOLBAR_HORIZONTAL_PADDING` | const | 268–268 | 1 | — | — |
| `EVENT_PUMP` | const | 153–153 | 1 | — | — |
| `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` | const | 179–179 | 1 | — | — |
| `EXTERNAL_EXISTENCE_POLL_INTERVAL` | const | 174–174 | 1 | — | — |
| `EditorBlockLayout` | struct | 5633–5644 | 12 | — | — |
| `EditorDragAutoscroll` | struct | 5690–5701 | 12 | — | — |
| `EditorFontMetricsCache` | struct | 5755–5761 | 7 | — | — |
| `EditorNumberShapeCache` | struct | 5814–5819 | 6 | — | — |
| `EditorNumberShapeCacheEntry` | struct | 5809–5812 | 4 | — | — |
| `EditorNumberShapeKey` | struct | 5802–5807 | 6 | — | — |
| `EditorPagePath` | struct | 898–921 | 24 | — | — |
| `EditorPageTurn` | enum | 6374–6391 | 18 | — | — |
| `EditorPointerCellLayout` | struct | 5681–5688 | 8 | — | — |
| `EditorPointerRowLayout` | struct | 5664–5679 | 16 | — | — |
| `EditorPositionAuthority` | enum | 38969–38991 | 23 | — | — |
| `EditorPreparedBlockCache` | struct | 5777–5782 | 6 | — | — |
| `EditorPreparedBlockCacheEntry` | struct | 5772–5775 | 4 | — | — |
| `EditorPreparedBlockKey` | struct | 5763–5770 | 8 | — | — |
| `EditorScrollRequest` | struct | 6338–6372 | 35 | — | — |
| `EditorScrollbarFrameUnits` | struct | 38955–38967 | 13 | — | — |
| `EditorShapedLineCache` | struct | 5795–5800 | 6 | — | — |
| `EditorShapedLineCacheEntry` | struct | 5790–5793 | 4 | — | — |
| `EditorShapedLineKey` | struct | 5784–5788 | 5 | — | — |
| `EditorShapedLineLayout` | struct | 5322–5327 | 6 | — | — |
| `EditorSurface` | struct | 6099–6111 | 13 | — | — |
| `EditorTableMetrics` | struct | 5821–5826 | 6 | — | — |
| `EditorTableMetricsCache` | struct | 5834–5844 | 11 | — | — |
| `EditorTableMetricsEntry` | struct | 5828–5832 | 5 | — | — |
| `EditorTextLayout` | enum | 5388–5392 | 5 | — | — |
| `EditorTypographySignature` | struct | 6090–6097 | 8 | — | — |
| `ExpectedSelfRename` | struct | 2582–2587 | 6 | — | — |
| `ExternalClosePrompt` | struct | 5316–5320 | 5 | — | — |
| `FIND_BAR_ACTION_WIDTH` | const | 644–648 | 5 | — | — |
| `FIND_BAR_ALL_WIDTH` | const | 675–680 | 6 | — | — |
| `FIND_BAR_COLUMNS` | const | 651–673 | 23 | — | — |
| `FIND_BAR_CONTROL_SIZE` | const | 625–629 | 5 | — | — |
| `FIND_BAR_EDGE_INSET` | const | 615–616 | 2 | — | — |
| `FIND_BAR_FIELD_COLUMN` | const | 649–650 | 2 | — | — |
| `FIND_BAR_GAP` | const | 639–640 | 2 | — | — |
| `FIND_BAR_MIN_WIDTH` | const | 610–614 | 5 | — | — |
| `FIND_BAR_OPTIONS_WIDTH` | const | 632–638 | 7 | — | — |
| `FIND_BAR_OPTION_GAP` | const | 641–643 | 3 | — | — |
| `FIND_BAR_OPTION_SIZE` | const | 630–631 | 2 | — | — |
| `FIND_BAR_STANDARD_WIDTH` | const | 603–609 | 7 | — | — |
| `FIND_BAR_WIDEN_STRIP_WIDTH` | const | 617–624 | 8 | — | — |
| `FIND_COUNT_ALPHA` | const | 699–704 | 6 | — | — |
| `FIND_COUNT_EMPTY_ALPHA` | const | 705–705 | 1 | — | — |
| `FIND_COUNT_PENDING_LABEL` | const | 724–730 | 7 | — | — |
| `FIND_END_OF_MATCHES_NOTICE` | const | 717–722 | 6 | — | — |
| `FIND_EVENT_ALPHA` | const | 706–706 | 1 | — | — |
| `FIND_EVENT_FADE` | const | 692–697 | 6 | — | — |
| `FIND_EVENT_TTL` | const | 689–690 | 2 | — | — |
| `FIND_FIELD_FONT_BASE` | const | 599–601 | 3 | — | — |
| `FIND_MATCH_CORNER_RADIUS` | const | 741–746 | 6 | — | — |
| `FIND_MATCH_OUTLINE_WIDTH` | const | 736–740 | 5 | — | — |
| `FIND_NO_MORE_ABOVE` | const | 734–734 | 1 | — | — |
| `FIND_NO_MORE_BELOW` | const | 731–733 | 3 | — | — |
| `FIND_REGEX_METACHARACTERS` | const | 708–715 | 8 | — | — |
| `FIND_START_OF_MATCHES_NOTICE` | const | 723–723 | 1 | — | — |
| `FLAT_PREVIEW_CACHE_MAX` | const | 240–245 | 6 | — | — |
| `FLAT_PREVIEW_WINDOW_AHEAD` | const | 233–238 | 6 | — | — |
| `FLAT_PREVIEW_WINDOW_BACK` | const | 226–231 | 6 | — | — |
| `FLAT_ROW_PREVIEW_MAX_CHARS` | const | 217–224 | 8 | — | — |
| `FLAT_TWO_LINE_LINE_HEIGHT` | const | 247–248 | 2 | — | — |
| `FLAT_TWO_LINE_PREVIEW_SCALE` | const | 250–252 | 3 | — | — |
| `FileOperationKind` | enum | 5264–5282 | 19 | — | — |
| `FileTooltipOverlay` | struct | 6259–6267 | 9 | — | — |
| `FileTooltipPlacement` | enum | 6253–6257 | 5 | — | — |
| `FileTooltipPreview` | struct | 6269–6278 | 10 | — | — |
| `FlatPreviewEntry` | struct | 1509–1521 | 13 | — | — |
| `FontSettingTarget` | enum | 2759–2765 | 7 | — | — |
| `GIT_CHANGES_REFRESH_INTERVAL` | const | 552–552 | 1 | — | — |
| `GIT_HISTORY_LIMIT` | const | 553–553 | 1 | — | — |
| `GIT_HISTORY_POPUP_GAP` | const | 522–522 | 1 | — | — |
| `GIT_STATUS_DELAY` | const | 551–551 | 1 | — | — |
| `GLYPHS` | const | 988–988 | 1 | — | `loading_spinner_glyph` |
| `GitRenameInFlight` | struct | 2623–2629 | 7 | — | — |
| `INDEX_HEALTH_RECHECK_DELAY` | const | 168–168 | 1 | — | — |
| `INLINE_TITLE_BOTTOM_PADDING` | const | 256–258 | 3 | — | — |
| `INLINE_TITLE_FONT_SCALE` | const | 254–254 | 1 | — | — |
| `INLINE_TITLE_ROW_HEIGHT` | const | 255–255 | 1 | — | — |
| `LIVE_VIEW_STATE_CAPTURE_INTERVAL` | const | 166–166 | 1 | — | — |
| `LandingWindow` | struct | 1896–1904 | 9 | pub | — |
| `LinkDestination` | enum | 6827–6836 | 10 | — | — |
| `MAX_ACTIVITY_RAIL_PLUGIN_MODES` | const | 443–456 | 14 | — | — |
| `MAX_RUN` | const | 1309–1309 | 1 | — | `soft_wrap_filename` |
| `MEASURED_STEP` | const | 40761–40761 | 1 | — | `tests::editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture` |
| `MINIMAP_AUTO_LINE_THRESHOLD` | const | 556–556 | 1 | — | — |
| `MINIMAP_DRAG_THRESHOLD_PX` | const | 559–559 | 1 | — | — |
| `MINIMAP_RETRY_DELAY` | const | 555–555 | 1 | — | — |
| `MINIMAP_UPDATE_DELAY` | const | 554–554 | 1 | — | — |
| `MINIMAP_WHEEL_LINE_PX` | const | 557–557 | 1 | — | — |
| `MINIMAP_WHEEL_SCROLL_MULTIPLIER` | const | 558–558 | 1 | — | — |
| `MinimapPointerGesture` | struct | 5206–5213 | 8 | — | — |
| `NORMAL_TOPBAR_HEIGHT` | const | 280–287 | 8 | — | — |
| `NavigationDisposition` | enum | 2700–2704 | 5 | — | — |
| `PAGE_SCROLL_HISTORY_LIMIT` | const | 588–590 | 3 | — | — |
| `PAGE_SCROLL_OVERLAP_LINES` | const | 573–587 | 15 | — | — |
| `PageSim` | struct | 39601–39613 | 13 | — | `tests` |
| `PendingEditorBlockLayout` | struct | 5703–5715 | 13 | — | — |
| `PendingFileOperation` | struct | 5304–5308 | 5 | — | — |
| `PendingGitRenameDecision` | struct | 2610–2621 | 12 | — | — |
| `PendingReadAloudDocumentChange` | struct | 6330–6336 | 7 | — | — |
| `PendingRenamePreview` | struct | 2589–2608 | 20 | — | — |
| `PendingSpellSuggestion` | struct | 2683–2687 | 5 | — | — |
| `PendingTransformPreview` | struct | 5729–5735 | 7 | — | — |
| `PendingTtsAction` | enum | 6321–6328 | 8 | — | — |
| `PendingTtsConsent` | struct | 6315–6319 | 5 | — | — |
| `PendingVaultSwitch` | struct | 5310–5314 | 5 | — | — |
| `PluginCommandChoice` | struct | 5737–5741 | 5 | — | — |
| `PluginCommandPicker` | struct | 5743–5753 | 11 | — | — |
| `QueuedTtsRender` | struct | 6308–6313 | 6 | — | — |
| `RAIL_BUTTON_SIZE` | const | 424–429 | 6 | — | — |
| `RAIL_HORIZONTAL_PADDING` | const | 432–432 | 1 | — | — |
| `RAIL_ICON_SIZE` | const | 430–430 | 1 | — | — |
| `RAIL_ITEM_GAP` | const | 431–431 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_ALPHA` | const | 441–441 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_HEIGHT` | const | 440–440 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_WIDTH` | const | 434–439 | 6 | — | — |
| `READ_ALOUD_TIMELINE_BUCKETS` | const | 30128–30128 | 1 | — | `impl WorkspaceWindow::render_read_aloud_launch_panel` |
| `RenameEdit` | struct | 2569–2580 | 12 | — | — |
| `RenameSurface` | enum | 2562–2567 | 6 | — | — |
| `RenameWordClass` | enum | 38472–38477 | 6 | — | — |
| `ReplaceUndoReveal` | struct | 6416–6431 | 16 | — | — |
| `SCROLLBAR_INSET` | const | 180–180 | 1 | — | — |
| `SCROLLBAR_MIN_THUMB` | const | 182–182 | 1 | — | — |
| `SCROLLBAR_WIDTH` | const | 181–181 | 1 | — | — |
| `SCROLL_TO_TOP_FRAME` | const | 561–561 | 1 | — | — |
| `SCROLL_TO_TOP_FRAMES` | const | 560–560 | 1 | — | — |
| `SEARCH_DELAY` | const | 155–155 | 1 | — | — |
| `SEARCH_MIN_INDEXED_QUERY_CHARS` | const | 515–521 | 7 | — | — |
| `SESSION_WRITE_DELAY` | const | 165–165 | 1 | — | — |
| `SIDEBAR_FILTER_CLEAR_INSET` | const | 213–213 | 1 | — | — |
| `SIDEBAR_FILTER_CLEAR_RESERVE` | const | 214–215 | 2 | — | — |
| `SIDEBAR_FILTER_CLEAR_SIZE` | const | 206–212 | 7 | — | — |
| `SIDEBAR_FILTER_HEIGHT` | const | 193–204 | 12 | — | — |
| `SIDEBAR_FILTER_INPUT_HEIGHT` | const | 205–205 | 1 | — | — |
| `SIDEBAR_RESIZE_GRAB_GROUP` | const | 191–191 | 1 | — | — |
| `SIDEBAR_RESIZE_GRAB_OUTSIDE` | const | 190–190 | 1 | — | — |
| `SIDEBAR_RESIZE_GRAB_WIDTH` | const | 189–189 | 1 | — | — |
| `SIDEBAR_VIEW_STATE_CAPTURE_INTERVAL` | const | 167–167 | 1 | — | — |
| `SPINNER_GLYPH_STEP` | const | 972–978 | 7 | — | — |
| `SPOTLIGHT_CONTENT_DELAY` | const | 156–156 | 1 | — | — |
| `STABLE_STEP` | const | 40760–40760 | 1 | — | `tests::editor_scrollbar_frame_units_never_alternate_authorities_during_a_wheel_gesture` |
| `STATUS_BAR_HEIGHT` | const | 417–422 | 6 | — | — |
| `ScrollbarDrag` | struct | 5200–5204 | 5 | — | — |
| `ScrollbarKind` | enum | 5190–5198 | 9 | — | — |
| `SettingsSection` | enum | 2706–2716 | 11 | — | — |
| `SettingsWindow` | struct | 2778–2798 | 21 | pub | — |
| `SidebarFileView` | enum | 5215–5219 | 5 | — | — |
| `SidebarFilterState` | type alias | 5255–5262 | 8 | — | — |
| `SidebarPanelMode` | enum | 5221–5226 | 6 | — | — |
| `SpellSuggestionMenu` | struct | 2689–2698 | 10 | — | — |
| `TABBAR_HEIGHT` | const | 415–415 | 1 | — | — |
| `TABLE_CELL_PADDING_X` | const | 544–545 | 2 | — | — |
| `TABLE_CELL_RULE_WIDTH` | const | 546–547 | 2 | — | — |
| `TABLE_ROW_EDGE_WIDTH` | const | 548–549 | 2 | — | — |
| `TAB_LABEL_TINT_ALPHA` | const | 1131–1138 | 8 | — | — |
| `TAB_LABEL_TINT_ALPHA_ACTIVE` | const | 1139–1139 | 1 | — | — |
| `TOOLTIP_PREVIEW_LINE_CHARS` | const | 748–753 | 6 | — | — |
| `TOPBAR_CONTROL_HEIGHT` | const | 277–277 | 1 | — | — |
| `TOPBAR_CONTROL_WIDTH` | const | 269–276 | 8 | — | — |
| `TOPBAR_ICON_SIZE` | const | 278–278 | 1 | — | — |
| `TOP_CHROME_COLLAPSED_WIDTH` | const | 508–513 | 6 | — | — |
| `TRANSFORM_PREVIEW_OVERDRAW_PX` | const | 550–550 | 1 | — | — |
| `TREE_DRAG_THRESHOLD_PX` | const | 259–259 | 1 | — | — |
| `TREE_LABEL_OPTIONS` | const | 1109–1117 | 9 | — | — |
| `TreeDragState` | struct | 5228–5234 | 7 | — | — |
| `TreeProjectionCache` | struct | 6207–6214 | 8 | — | — |
| `TtsRenderQueueTooltip` | struct | 6280–6282 | 3 | — | — |
| `UI_ZOOM_STEP` | const | 592–592 | 1 | — | — |
| `VaultManagerMenuState` | struct | 1890–1894 | 5 | — | — |
| `WINDOWS_CAPTION_BUTTON_WIDTH` | const | 288–295 | 8 | — | — |
| `WINDOWS_FLOATING_CAPTION_HEIGHT` | const | 296–302 | 7 | — | — |
| `WorkspaceWindow` | struct | 6433–6825 | 393 | pub | — |
| `_` | const | 682–687 | 6 | — | — |
| `a_block_is_as_tall_as_its_wrapped_lines_paint` | fn | 40920–40966 | 47 | — | `tests` |
| `a_flat_preview_collapses_line_breaks_to_single_spaces` | fn | 41887–41898 | 12 | — | `iteration27_rename_tests` |
| `a_flat_preview_is_capped_at_128_characters_and_marks_the_cut` | fn | 41900–41925 | 26 | — | `iteration27_rename_tests` |
| `a_flat_preview_window_is_clamped_to_the_rows_it_has` | fn | 41927–41946 | 20 | — | `iteration27_rename_tests` |
| `a_hand_drag_names_its_own_position_and_keeps_the_end_claim` | fn | 40856–40918 | 63 | — | `tests` |
| `a_match_is_split_into_one_segment_per_visual_row` | fn | 40181–40224 | 44 | — | `tests` |
| `a_page_step_is_one_viewport_less_the_overlap` | fn | 39575–39599 | 25 | — | `tests` |
| `a_page_step_is_the_same_distance_however_old_the_frame_is` | fn | 39785–39829 | 45 | — | `tests` |
| `a_page_target_lands_inside_the_block_that_contains_it` | fn | 39831–39872 | 42 | — | `tests` |
| `a_page_turn_animates_as_one_decelerating_motion_in_both_dir…` | fn | 39976–40021 | 46 | — | `tests` |
| `a_page_up_animates_from_the_reader_onto_the_remembered_posi…` | fn | 40066–40112 | 47 | — | `tests` |
| `a_rename_lane_prefers_its_measured_width_over_its_estimate` | fn | 41665–41693 | 29 | — | `iteration27_rename_tests` |
| `a_replacement_is_summarised_in_characters` | fn | 40299–40352 | 54 | — | `tests` |
| `a_rows_visible_text_never_contains_a_line_ending` | fn | 40263–40297 | 35 | — | `tests` |
| `a_scaled_length_carries_the_same_factor_as_the_text_it_holds` | fn | 41602–41624 | 23 | — | `iteration27_rename_tests` |
| `a_scaled_length_grows_with_the_font_size_and_the_zoom` | fn | 41639–41658 | 20 | — | `iteration27_rename_tests` |
| `a_scaled_length_is_its_nominal_value_at_the_reference_font_…` | fn | 41626–41637 | 12 | — | `iteration27_rename_tests` |
| `a_scrollbar_unit_survives_the_round_trip_through_a_block_of…` | fn | 40671–40736 | 66 | — | `tests` |
| `a_selection_highlight_falls_in_one_half_of_the_caret_split` | fn | 41713–41743 | 31 | — | `iteration27_rename_tests` |
| `a_stable_block_height_is_at_least_one_row` | fn | 40738–40748 | 11 | — | `tests` |
| `a_tab_ground_is_the_theme_surface_until_a_label_tints_it` | fn | 41745–41778 | 34 | — | `iteration27_rename_tests` |
| `a_table_row_answers_with_the_cell_under_the_pointer` | fn | 41040–41085 | 46 | — | `tests` |
| `a_wrap_boundary_byte_opens_the_row_below_it` | fn | 41565–41587 | 23 | — | `iteration27_rename_tests` |
| `accept_search_suggestion` | method | 14154–14168 | 15 | — | `impl WorkspaceWindow` |
| `activate_global_search` | method | 21431–21454 | 24 | — | `impl WorkspaceWindow` |
| `activate_outline_heading` | method | 25765–25802 | 38 | — | `impl WorkspaceWindow` |
| `activate_search_result_row` | method | 27067–27086 | 20 | — | `impl WorkspaceWindow` |
| `activate_search_selection` | method | 14664–14776 | 113 | — | `impl WorkspaceWindow` |
| `activate_tab_flow` | method | 10998–11029 | 32 | — | `impl WorkspaceWindow` |
| `active_caret_is_far_offscreen` | method | 12007–12046 | 40 | — | `impl WorkspaceWindow` |
| `active_caret_popup_anchor` | method | 15291–15305 | 15 | — | `impl WorkspaceWindow` |
| `active_document_file_name` | method | 9355–9363 | 9 | — | `impl WorkspaceWindow` |
| `active_filter_target` | method | 13510–13519 | 10 | — | `impl WorkspaceWindow` |
| `active_git_file_changed` | method | 28122–28135 | 14 | — | `impl WorkspaceWindow` |
| `activity_rail_insertion_line_for` | method | 24936–24940 | 5 | — | `impl WorkspaceWindow` |
| `activity_rail_order_keeps_sections_local_and_new_items_stab…` | fn | 40500–40527 | 28 | — | `tests` |
| `activity_rail_order_retains_hidden_plugin_position_during_v…` | fn | 40529–40556 | 28 | — | `tests` |
| `activity_rail_plugin_key` | fn | 1037–1039 | 3 | — | — |
| `adjust_font` | method | 3501–3517 | 17 | — | `impl SettingsWindow` |
| `adjust_font_size` | method | 32051–32069 | 19 | — | `impl WorkspaceWindow` |
| `adjust_read_aloud_chunk_target` | method | 7778–7789 | 12 | — | `impl WorkspaceWindow` |
| `adjust_read_aloud_speed` | method | 7741–7746 | 6 | — | `impl WorkspaceWindow` |
| `advance_pending_file_operation` | method | 12762–12776 | 15 | — | `impl WorkspaceWindow` |
| `advance_pending_git_commit` | method | 18837–18859 | 23 | — | `impl WorkspaceWindow` |
| `advance_pending_vault_switch` | method | 19472–19486 | 15 | — | `impl WorkspaceWindow` |
| `an_over_estimated_lane_is_what_left_the_caret_off_the_edge` | fn | 41695–41711 | 17 | — | `iteration27_rename_tests` |
| `animate_editor_scroll_to_progress` | method | 21227–21284 | 58 | — | `impl WorkspaceWindow` |
| `animate_far_offscreen_enter_to_caret` | method | 12048–12092 | 45 | — | `impl WorkspaceWindow` |
| `animated_page_turn` | fn | 39888–39909 | 22 | — | `tests` |
| `apply_context_menu_spelling` | method | 15503–15524 | 22 | — | `impl WorkspaceWindow` |
| `apply_deferred_session_dirty` | method | 22944–22959 | 16 | — | `impl WorkspaceWindow` |
| `apply_editor_font_preset` | method | 3569–3578 | 10 | — | `impl SettingsWindow` |
| `apply_editor_font_preset` | method | 32088–32098 | 11 | — | `impl WorkspaceWindow` |
| `apply_event` | method | 9654–10108 | 455 | — | `impl WorkspaceWindow` |
| `apply_find_replacement` | method | 15876–15978 | 103 | — | `impl WorkspaceWindow` |
| `apply_find_result` | method | 16167–16229 | 63 | — | `impl WorkspaceWindow` |
| `apply_git_result` | method | 18337–18714 | 378 | — | `impl WorkspaceWindow` |
| `apply_markdown_code_block` | method | 21687–21714 | 28 | — | `impl WorkspaceWindow` |
| `apply_markdown_heading` | method | 21663–21685 | 23 | — | `impl WorkspaceWindow` |
| `apply_markdown_separator` | method | 21636–21661 | 26 | — | `impl WorkspaceWindow` |
| `apply_markdown_wrap` | method | 21612–21634 | 23 | — | `impl WorkspaceWindow` |
| `apply_minimap_result` | method | 16780–16802 | 23 | — | `impl WorkspaceWindow` |
| `apply_pending_search_jump` | method | 14778–14827 | 50 | — | `impl WorkspaceWindow` |
| `apply_plugin_result` | method | 9485–9592 | 108 | — | `impl WorkspaceWindow` |
| `apply_reconciled_vault` | method | 10110–10182 | 73 | — | `impl WorkspaceWindow` |
| `apply_rename_pointer_press` | fn | 38545–38563 | 19 | — | — |
| `apply_save_result` | method | 19099–19377 | 279 | — | `impl WorkspaceWindow` |
| `apply_scrollbar_progress` | method | 21151–21225 | 75 | — | `impl WorkspaceWindow` |
| `apply_search_highlight_result` | method | 15147–15174 | 28 | — | `impl WorkspaceWindow` |
| `apply_search_input_history` | method | 13880–13890 | 11 | — | `impl WorkspaceWindow` |
| `apply_search_result` | method | 14960–15098 | 139 | — | `impl WorkspaceWindow` |
| `apply_selected_spell_suggestion` | method | 15483–15501 | 19 | — | `impl WorkspaceWindow` |
| `apply_spell_popup_result` | method | 15427–15481 | 55 | — | `impl WorkspaceWindow` |
| `apply_spell_suggestion_result` | method | 15418–15425 | 8 | — | `impl WorkspaceWindow` |
| `apply_spellcheck_result` | method | 15248–15289 | 42 | — | `impl WorkspaceWindow` |
| `apply_to_workspace` | method | 2924–2975 | 52 | — | `impl SettingsWindow` |
| `apply_transform_preview` | method | 9613–9652 | 40 | — | `impl WorkspaceWindow` |
| `approve_pending_tts_consent` | method | 8368–8394 | 27 | — | `impl WorkspaceWindow` |
| `arm_pending_rename_preview` | method | 12790–12809 | 20 | — | `impl WorkspaceWindow` |
| `arm_scrollbar_drag` | method | 21120–21149 | 30 | — | `impl WorkspaceWindow` |
| `assert_page_turn_is_one_motion` | fn | 39922–39974 | 53 | — | `tests` |
| `async_channel::{Receiver, Sender}` | use | 83–83 | 1 | — | `async_channel` |
| `at` | method | 924–931 | 8 | — | `impl EditorPagePath` |
| `attach_file_tooltip_preview` | method | 20199–20220 | 22 | — | `impl WorkspaceWindow` |
| `begin_activity_rail_drag` | method | 24942–24948 | 7 | — | `impl WorkspaceWindow` |
| `begin_editor_click_selection` | method | 11371–11408 | 38 | — | `impl WorkspaceWindow` |
| `begin_editor_selection` | method | 11330–11369 | 40 | — | `impl WorkspaceWindow` |
| `begin_external_remove_export` | method | 23454–23464 | 11 | — | `impl WorkspaceWindow` |
| `begin_file_operation` | method | 12687–12760 | 74 | — | `impl WorkspaceWindow` |
| `begin_file_tooltip` | method | 20153–20197 | 45 | — | `impl WorkspaceWindow` |
| `begin_filter_pointer` | method | 13606–13647 | 42 | — | `impl WorkspaceWindow` |
| `begin_find_field_pointer` | method | 29240–29269 | 30 | — | `impl WorkspaceWindow` |
| `begin_minimap_gesture` | method | 17900–17954 | 55 | — | `impl WorkspaceWindow` |
| `begin_move` | method | 12963–12976 | 14 | — | `impl WorkspaceWindow` |
| `begin_open_vault` | method | 19576–19589 | 14 | — | `impl WorkspaceWindow` |
| `begin_rename_on` | method | 12312–12351 | 40 | — | `impl WorkspaceWindow` |
| `begin_rename_selected` | method | 12294–12310 | 17 | — | `impl WorkspaceWindow` |
| `begin_right_pane_resize` | method | 20587–20595 | 9 | — | `impl WorkspaceWindow` |
| `begin_scrollbar_drag` | method | 21064–21086 | 23 | — | `impl WorkspaceWindow` |
| `begin_search_input_pointer` | method | 13405–13446 | 42 | — | `impl WorkspaceWindow` |
| `begin_search_result_tooltip` | method | 20239–20287 | 49 | — | `impl WorkspaceWindow` |
| `begin_sidebar_resize` | method | 20487–20490 | 4 | — | `impl WorkspaceWindow` |
| `begin_theme_preview` | method | 2977–2981 | 5 | — | `impl SettingsWindow` |
| `begin_trash` | method | 13018–13039 | 22 | — | `impl WorkspaceWindow` |
| `begin_tree_drag_candidate` | method | 19828–19840 | 13 | — | `impl WorkspaceWindow` |
| `block` | method | 5647–5649 | 3 | — | `impl EditorBlockLayout` |
| `bounds` | method | 5409–5416 | 8 | — | `impl EditorTextLayout` |
| `bounds_for_range` | method | 35201–35297 | 97 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `breadcrumb_parts` | fn | 1246–1272 | 27 | — | — |
| `build_read_aloud_recording_request` | method | 8889–8933 | 45 | — | `impl WorkspaceWindow` |
| `cancel_editor_scroll_tween` | method | 17213–17224 | 12 | — | `impl WorkspaceWindow` |
| `cancel_external_close_prompt` | method | 23396–23405 | 10 | — | `impl WorkspaceWindow` |
| `cancel_pending_caret_reveal` | method | 11998–12005 | 8 | — | `impl WorkspaceWindow` |
| `cancel_pending_file_operation_for` | method | 12778–12788 | 11 | — | `impl WorkspaceWindow` |
| `cancel_pending_tts_consent` | method | 8396–8399 | 4 | — | `impl WorkspaceWindow` |
| `cancel_pending_vault_switch_for` | method | 19488–19498 | 11 | — | `impl WorkspaceWindow` |
| `cancel_read_aloud_render` | method | 9062–9080 | 19 | — | `impl WorkspaceWindow` |
| `cancel_theme_preview` | method | 3050–3058 | 9 | pub | `impl SettingsWindow` |
| `cancel_transform_preview` | method | 9605–9611 | 7 | — | `impl WorkspaceWindow` |
| `caption_button` | fn | 361–389 | 29 | — | — |
| `capture_active_view_state` | method | 11071–11102 | 32 | — | `impl WorkspaceWindow` |
| `capture_edit_scroll_anchor` | method | 11938–11955 | 18 | — | `impl WorkspaceWindow` |
| `capture_live_view_state_if_changed` | method | 11104–11157 | 54 | — | `impl WorkspaceWindow` |
| `capture_sidebar_view_state_if_changed` | method | 23255–23267 | 13 | — | `impl WorkspaceWindow` |
| `capture_sidebar_view_state_model` | method | 23208–23253 | 46 | — | `impl WorkspaceWindow` |
| `caret_offset_after_edit` | method | 15820–15825 | 6 | — | `impl WorkspaceWindow` |
| `caret_position_for_index` | method | 5455–5470 | 16 | — | `impl EditorTextLayout` |
| `caret_visibility_scroll_delta` | fn | 38657–38681 | 25 | — | — |
| `caret_visibility_scroll_delta_only_moves_after_crossing_vie…` | fn | 41130–41135 | 6 | — | `tests` |
| `center_fixed_row_list_item` | fn | 39173–39180 | 8 | — | — |
| `centre_editor_list_on_top` | method | 17123–17137 | 15 | — | `impl WorkspaceWindow` |
| `centre_outline_row` | method | 25583–25600 | 18 | — | `impl WorkspaceWindow` |
| `centred_scroll_row_offset` | method | 17096–17121 | 26 | — | `impl WorkspaceWindow` |
| `character_count` | fn | 36908–36915 | 8 | — | — |
| `character_index_for_point` | method | 35299–35362 | 64 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `chrome` | fn | 41336–41345 | 10 | — | `iteration33_table_layout_tests` |
| `civil_from_days` | fn | 1344–1355 | 12 | — | — |
| `clamp_char_boundary` | fn | 38446–38455 | 10 | — | — |
| `clear_filter` | method | 13708–13715 | 8 | — | `impl WorkspaceWindow` |
| `clear_find_results` | method | 16255–16268 | 14 | — | `impl WorkspaceWindow` |
| `clear_plugin_secret` | method | 3280–3308 | 29 | — | `impl SettingsWindow` |
| `clear_read_aloud_consent_for_plugin` | method | 3210–3236 | 27 | — | `impl SettingsWindow` |
| `clear_read_aloud_render_queue` | method | 9082–9091 | 10 | — | `impl WorkspaceWindow` |
| `clear_search_highlights` | method | 15602–15611 | 10 | — | `impl WorkspaceWindow` |
| `clear_spellcheck_pass` | method | 15176–15184 | 9 | — | `impl WorkspaceWindow` |
| `clip_highlights` | fn | 38432–38444 | 13 | — | — |
| `close` | fn | 41332–41334 | 3 | — | `iteration33_table_layout_tests` |
| `close_find_in_file` | method | 15645–15655 | 11 | — | `impl WorkspaceWindow` |
| `close_git_preview` | method | 18073–18092 | 20 | — | `impl WorkspaceWindow` |
| `close_pending_tabs_for_document` | method | 22304–22325 | 22 | — | `impl WorkspaceWindow` |
| `close_read_aloud_panel` | method | 8090–8099 | 10 | — | `impl WorkspaceWindow` |
| `close_read_aloud_settings` | method | 8128–8131 | 4 | — | `impl WorkspaceWindow` |
| `close_settings` | method | 20479–20485 | 7 | — | `impl WorkspaceWindow` |
| `close_spotlight` | method | 14106–14125 | 20 | — | `impl WorkspaceWindow` |
| `close_tab` | method | 22564–22592 | 29 | — | `impl WorkspaceWindow` |
| `close_vault_switcher` | method | 20417–20426 | 10 | — | `impl WorkspaceWindow` |
| `code_block_copy_range` | fn | 38747–38772 | 26 | — | — |
| `code_block_copy_range_does_not_skip_source_without_opening_…` | fn | 41219–41226 | 8 | — | `tests` |
| `code_block_header_controls_are_owned_only_by_opening_fence` | fn | 41208–41217 | 10 | — | `tests` |
| `code_block_rounding` | fn | 38720–38745 | 26 | — | — |
| `code_block_rounding_is_stable_when_fence_markers_toggle` | fn | 41228–41247 | 20 | — | `tests` |
| `collapse_tree_button` | method | 25958–26020 | 63 | — | `impl WorkspaceWindow` |
| `commit_git_all` | method | 18238–18257 | 20 | — | `impl WorkspaceWindow` |
| `commit_git_change` | method | 18259–18285 | 27 | — | `impl WorkspaceWindow` |
| `commit_git_staged` | method | 18217–18236 | 20 | — | `impl WorkspaceWindow` |
| `commit_rename` | method | 12591–12685 | 95 | — | `impl WorkspaceWindow` |
| `commit_theme_preview` | method | 3024–3048 | 25 | — | `impl SettingsWindow` |
| `compact_lru_if_needed` | method | 5926–5932 | 7 | — | `impl EditorPreparedBlockCache` |
| `compact_lru_if_needed` | method | 5995–6001 | 7 | — | `impl EditorShapedLineCache` |
| `compact_lru_if_needed` | method | 6064–6070 | 7 | — | `impl EditorNumberShapeCache` |
| `compact_single_line_preview` | fn | 36774–36785 | 12 | — | — |
| `configure_read_aloud_from_settings` | method | 3168–3208 | 41 | — | `impl SettingsWindow` |
| `configure_read_aloud_plugin` | method | 8133–8154 | 22 | — | `impl WorkspaceWindow` |
| `confirm_code_copy` | method | 7569–7602 | 34 | — | `impl WorkspaceWindow` |
| `confirm_external_close_save` | method | 23466–23560 | 95 | — | `impl WorkspaceWindow` |
| `content` | method | 39620–39624 | 5 | — | `impl PageSim` |
| `context_create_parent` | method | 22374–22382 | 9 | — | `impl WorkspaceWindow` |
| `control_button` | method | 3746–3771 | 26 | — | `impl SettingsWindow` |
| `copy_editor_selection` | method | 21766–21783 | 18 | — | `impl WorkspaceWindow` |
| `copy_filter_selection` | method | 13768–13774 | 7 | — | `impl WorkspaceWindow` |
| `copy_find_selection` | method | 16051–16058 | 8 | — | `impl WorkspaceWindow` |
| `copy_rename_selection` | method | 12477–12486 | 10 | — | `impl WorkspaceWindow` |
| `copy_search_input_selection` | method | 21874–21880 | 7 | — | `impl WorkspaceWindow` |
| `copy_vault_switcher_selection` | method | 21826–21832 | 7 | — | `impl WorkspaceWindow` |
| `crate::platform::media_session::{MediaSession, MediaSession…` | use | 1–3 | 3 | — | `crate::platform::media_session` |
| `crate::{app_events::AppEvent, bootstrap::{self, WorkspaceIn…` | use | 4–82 | 79 | — | `crate::{app_events::AppEvent, bootstrap::{self, WorkspaceInit}, commands::*, find_in_file::{FindRequest, FindResult, FindWorker, replacement_edits}, font_catalog::{FontCatalogWorker, with_recommended_fonts}, git::{GitRepoState, GitRequest, GitResult, GitWorker}, inline_image::{InlineImageCache, InlineImageOwner, InlineImageRequest, InlineImageState, InlineImageWorker, supported_data_image_target}, minimap::{MinimapRequest, MinimapSnapshot, MinimapWorker}, models::{ActiveGitFileStatus, AppModel, EditScrollAnchor, EditorViewState, FindBarWidth, FindField, FindOptions, FindRevealAnchor, FindState, GitUiState, HistoricalPreview, PendingGitCommit, PendingSearchJump, SPOTLIGHT_FIELD_ANCHOR, SearchMode, SearchResultRow, SearchResultRowKind, SearchState, TabId, VaultModel, WorkspaceBlockTarget, spotlight_results_surface_height}, platform::paths::{move_prompt_options, plugin_prompt_options, theme_prompt_options, vault_prompt_options}, plugins::{PluginCatalog, PluginRunRequest, PluginRunResult, PluginStore, PluginWorker, TransformInvocation, TransformPlan, read_aloud::{BufferItemState, PlaybackStatus, READ_ALOUD_BASE_PREFETCH_AHEAD, READ_ALOUD_SLOW_PREFETCH_AHEAD, ReadAloudRecorder, ReadAloudState, ReadAloudWorker, RecordingRequest, RecordingState, RecordingStatus, SpeakEventKind, SpeakRequest, SpeechBackend}, tts_host::{self, PluginTtsBackend}}, render_telemetry::{self, Counter, Stage}, rich_clipboard, search_highlight::{SearchHighlightRequest, SearchHighlightResult, SearchHighlightWorker}, spellcheck::{SpellSuggestionRequest, SpellSuggestionResult, SpellcheckRequest, SpellcheckResult, SpellcheckWorker}, spotlight::{commands::{SpotlightCommandAction, SpotlightCommandMatch}, frecency, model::{SpotlightItem, SpotlightScope, SpotlightScopeKind}}, theme, ui::{conflict_banner::CONFLICT_COPY, editor::{EDITOR_BLANK_LINE_HEIGHT, EDITOR_BOTTOM_PADDING, EDITOR_FALLBACK_CH_EM, EDITOR_HIDDEN_LINE_HEIGHT, EDITOR_HORIZONTAL_PADDING, EDITOR_READABLE_COLUMNS, EDITOR_TOP_PADDING, readable_content_width}, editor_block, file_tree::{VisibleTreeRow, flat_files_with_manual_order, matching_rows_with_manual_order, move_manual_path_before, ordered_flat_file_paths, ordered_paths, visible_rows_with_manual_order}, filter_field::{FilterField, FilterTarget}, icons, quick_open::{MAX_VISIBLE_RESULTS, MODAL_WIDTH}, right_pane::{self, RightPaneContent}, search_panel::{SEARCH_INPUT_HEIGHT, SEARCH_RESULT_HEIGHT, result_file_name, search_preview_excerpt, single_line_snippet, snippet_highlights}, shell::{ACCENT, ACTIVE_SEARCH_MATCH_BG, BG_CODE, BG_EDITOR, BG_HOVER, BG_ROOT, BG_SELECTED, BG_SIDEBAR, BG_TAB, BG_TAB_ACTIVE, BG_TAB_BAR, BG_TAB_INACTIVE, BORDER, CODE, EDITOR_SELECTION_BG, ERROR, ICON, ICON_MUTED, LINK, READ_ALOUD_LINE_BG, SCROLLBAR_THUMB, SEARCH_MATCH_BG, SEARCH_MATCH_OUTLINE, SUCCESS, TEXT, TEXT_CHROME, TEXT_MUTED, UI_FONT_FAMILY, WARNING}, sidebar::{FLAT_TWO_LINE_ROW_HEIGHT, SIDEBAR_TOOLBAR_HEIGHT, TREE_ROW_HEIGHT}, status_bar::save_label, tab_bar` |
| `current_editor_top_source_line` | method | 18058–18071 | 14 | — | `impl WorkspaceWindow` |
| `current_search_len` | method | 14077–14083 | 7 | — | `impl WorkspaceWindow` |
| `cut_editor_selection` | method | 21785–21813 | 29 | — | `impl WorkspaceWindow` |
| `cut_filter_selection` | method | 13776–13783 | 8 | — | `impl WorkspaceWindow` |
| `cut_find_selection` | method | 16060–16072 | 13 | — | `impl WorkspaceWindow` |
| `cut_rename_selection` | method | 12488–12498 | 11 | — | `impl WorkspaceWindow` |
| `cut_search_input_selection` | method | 21882–21888 | 7 | — | `impl WorkspaceWindow` |
| `cut_vault_switcher_selection` | method | 21834–21844 | 11 | — | `impl WorkspaceWindow` |
| `cycle_font` | method | 3468–3499 | 32 | — | `impl SettingsWindow` |
| `cycle_read_aloud_model` | method | 7724–7739 | 16 | — | `impl WorkspaceWindow` |
| `cycle_read_aloud_provider` | method | 7680–7705 | 26 | — | `impl WorkspaceWindow` |
| `cycle_read_aloud_request_mode` | method | 7763–7776 | 14 | — | `impl WorkspaceWindow` |
| `cycle_read_aloud_style` | method | 7748–7761 | 14 | — | `impl WorkspaceWindow` |
| `cycle_read_aloud_voice` | method | 7707–7722 | 16 | — | `impl WorkspaceWindow` |
| `cycle_tab` | method | 22342–22356 | 15 | — | `impl WorkspaceWindow` |
| `default_font_family` | method | 3545–3552 | 8 | — | `impl SettingsWindow` |
| `default_rename_stem` | method | 12521–12557 | 37 | — | `impl WorkspaceWindow` |
| `delete_filter_text` | method | 13700–13706 | 7 | — | `impl WorkspaceWindow` |
| `delete_rename_selection` | fn | 38597–38605 | 9 | — | — |
| `delete_search_input_text` | method | 13945–13963 | 19 | — | `impl WorkspaceWindow` |
| `detach_removed_external_document` | method | 23294–23330 | 37 | — | `impl WorkspaceWindow` |
| `disable_read_aloud_follow_for_manual_caret` | method | 7849–7891 | 43 | — | `impl WorkspaceWindow` |
| `disable_read_aloud_follow_for_manual_scroll` | method | 7828–7847 | 20 | — | `impl WorkspaceWindow` |
| `disable_sidebar_follow_for_manual_scroll` | method | 22915–22942 | 28 | — | `impl WorkspaceWindow` |
| `discard_external_close_prompt` | method | 23407–23429 | 23 | — | `impl WorkspaceWindow` |
| `dispatch_git_commit` | method | 18756–18781 | 26 | — | `impl WorkspaceWindow` |
| `dispatch_git_rename_operation` | method | 12926–12961 | 36 | — | `impl WorkspaceWindow` |
| `dispatch_read_aloud_segment` | method | 8643–8698 | 56 | — | `impl WorkspaceWindow` |
| `display_name_for_path` | method | 14302–14306 | 5 | — | `impl WorkspaceWindow` |
| `display_name_for_search_path` | method | 14321–14326 | 6 | — | `impl WorkspaceWindow` |
| `display_path_item_detail` | method | 14328–14338 | 11 | — | `impl WorkspaceWindow` |
| `document_id_for_relative_path` | method | 23269–23276 | 8 | — | `impl WorkspaceWindow` |
| `document_language_for_path` | method | 14308–14319 | 12 | — | `impl WorkspaceWindow` |
| `document_scrollbar_progress_uses_stable_whole_document_units` | fn | 40645–40651 | 7 | — | `tests` |
| `drag_selection_autoscroll_ramps_from_the_viewport_edges` | fn | 41087–41128 | 42 | — | `tests` |
| `drag_selection_resolves_the_closest_row_outside_the_painted…` | fn | 41005–41038 | 34 | — | `tests` |
| `drain_media_session_events` | method | 8711–8749 | 39 | — | `impl WorkspaceWindow` |
| `drain_open_requests` | method | 7998–8025 | 28 | — | `impl WorkspaceWindow` |
| `drop` | method | 34818–34845 | 28 | — | `impl Drop for WorkspaceWindow` |
| `edit_history` | method | 22071–22121 | 51 | — | `impl WorkspaceWindow` |
| `edit_reveal_never_recenters_a_caret_that_is_already_visible` | fn | 41137–41141 | 5 | — | `tests` |
| `editor_accepts_platform_input` | method | 11865–11883 | 19 | — | `impl WorkspaceWindow` |
| `editor_block_for_offset` | method | 17183–17204 | 22 | — | `impl WorkspaceWindow` |
| `editor_block_has_dynamic_decorations` | fn | 35371–35399 | 29 | — | — |
| `editor_block_is_shaped_line_eligible` | fn | 35401–35415 | 15 | — | — |
| `editor_block_layout_for_line` | fn | 5652–5662 | 11 | — | — |
| `editor_block_line_height` | method | 20641–20653 | 13 | — | `impl WorkspaceWindow` |
| `editor_block_line_metric` | method | 20655–20666 | 12 | — | `impl WorkspaceWindow` |
| `editor_body_layout_local_byte` | fn | 38706–38718 | 13 | — | — |
| `editor_current_selection_range` | fn | 38797–38806 | 10 | — | — |
| `editor_drag_autoscroll_step` | fn | 38902–38931 | 30 | — | — |
| `editor_drag_autoscroll_velocity` | method | 11439–11448 | 10 | — | `impl WorkspaceWindow` |
| `editor_focus_mode_active` | method | 28137–28141 | 5 | — | `impl WorkspaceWindow` |
| `editor_fullscreen_remembers_whether_read_aloud_was_visible` | fn | 41780–41802 | 23 | — | `iteration27_rename_tests` |
| `editor_is_historical_preview` | method | 18018–18027 | 10 | — | `impl WorkspaceWindow` |
| `editor_is_read_only` | method | 16695–16706 | 12 | — | `impl WorkspaceWindow` |
| `editor_list_offsets_match` | fn | 964–970 | 7 | — | — |
| `editor_measured_row_height` | method | 17510–17531 | 22 | — | `impl WorkspaceWindow` |
| `editor_offset_for_pointer` | fn | 38202–38217 | 16 | — | — |
| `editor_page_anchor_is_current` | method | 17716–17725 | 10 | — | `impl WorkspaceWindow` |
| `editor_page_base_line` | method | 17698–17714 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_controls_enabled` | method | 17823–17845 | 23 | — | `impl WorkspaceWindow` |
| `editor_page_down_path` | fn | 934–946 | 13 | — | — |
| `editor_page_down_target` | method | 17631–17657 | 27 | — | `impl WorkspaceWindow` |
| `editor_page_history_is_stale` | method | 17792–17802 | 11 | — | `impl WorkspaceWindow` |
| `editor_page_metric_row_height` | method | 17491–17508 | 18 | — | `impl WorkspaceWindow` |
| `editor_page_metric_target` | method | 17659–17696 | 38 | — | `impl WorkspaceWindow` |
| `editor_page_offset_for_y` | fn | 815–896 | 82 | — | — |
| `editor_page_overlap_px` | method | 17533–17536 | 4 | — | `impl WorkspaceWindow` |
| `editor_page_path` | method | 17548–17578 | 31 | — | `impl WorkspaceWindow` |
| `editor_page_remembered_target` | method | 17727–17743 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_row_height` | method | 17473–17489 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_step_px` | method | 17538–17546 | 9 | — | `impl WorkspaceWindow` |
| `editor_page_target` | method | 17593–17629 | 37 | — | `impl WorkspaceWindow` |
| `editor_page_target_y` | fn | 795–813 | 19 | — | — |
| `editor_page_up_path` | fn | 948–962 | 15 | — | — |
| `editor_platform_replacement_range` | fn | 38683–38704 | 22 | — | — |
| `editor_pointer_row_for_point` | fn | 38170–38181 | 12 | — | — |
| `editor_pointer_row_for_selection` | fn | 38282–38303 | 22 | — | — |
| `editor_pointer_rows_are_current` | method | 17580–17591 | 12 | — | `impl WorkspaceWindow` |
| `editor_position_authority` | method | 20679–20686 | 8 | — | `impl WorkspaceWindow` |
| `editor_row_offset_in_block` | method | 17139–17181 | 43 | — | `impl WorkspaceWindow` |
| `editor_scroll_eased` | fn | 763–779 | 17 | — | — |
| `editor_scroll_owned_by_hand` | method | 20668–20677 | 10 | — | `impl WorkspaceWindow` |
| `editor_scroll_tween_line` | fn | 781–793 | 13 | — | — |
| `editor_scrollbar_frame_units` | fn | 38993–39036 | 44 | — | — |
| `editor_scrollbar_frame_units_never_alternate_authorities_du…` | fn | 40750–40802 | 53 | — | `tests` |
| `editor_scrollbar_frame_units_withhold_a_stale_document_end_…` | fn | 40804–40854 | 51 | — | `tests` |
| `editor_scrollbar_observed_units` | method | 20752–20831 | 80 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_row_height` | method | 20629–20639 | 11 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_target_offset` | method | 20833–20915 | 83 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_units` | method | 20688–20750 | 63 | — | `impl WorkspaceWindow` |
| `editor_selection_anchor_offset` | fn | 38788–38795 | 8 | — | — |
| `editor_shaped_line_canvas` | fn | 35682–35706 | 25 | — | — |
| `editor_shaped_number_canvas` | fn | 35660–35680 | 21 | — | — |
| `editor_shaped_text_runs` | fn | 35417–35477 | 61 | — | — |
| `editor_source_line_is_on_screen` | method | 16415–16436 | 22 | — | `impl WorkspaceWindow` |
| `editor_source_offset_from_utf16` | fn | 38808–38831 | 24 | — | — |
| `editor_source_range_from_utf16` | fn | 38833–38840 | 8 | — | — |
| `editor_text_metrics` | method | 6167–6204 | 38 | — | `impl EditorSurface` |
| `editor_utf16_range_from_source` | fn | 38842–38850 | 9 | — | — |
| `effective_external_status` | fn | 1357–1366 | 10 | — | — |
| `end_editor_selection` | method | 11434–11437 | 4 | — | `impl WorkspaceWindow` |
| `end_file_tooltip` | method | 20222–20237 | 16 | — | `impl WorkspaceWindow` |
| `end_filter_drag` | method | 13673–13675 | 3 | — | `impl WorkspaceWindow` |
| `end_right_pane_resize` | method | 20619–20627 | 9 | — | `impl WorkspaceWindow` |
| `end_scrollbar_drag` | method | 21317–21328 | 12 | — | `impl WorkspaceWindow` |
| `end_search_input_drag` | method | 13479–13481 | 3 | — | `impl WorkspaceWindow` |
| `end_sidebar_resize` | method | 20518–20525 | 8 | — | `impl WorkspaceWindow` |
| `enqueue_read_aloud_recording` | method | 8953–8965 | 13 | — | `impl WorkspaceWindow` |
| `ensure_active_caret_visible` | method | 12094–12104 | 11 | — | `impl WorkspaceWindow` |
| `ensure_active_caret_visible_after_edit` | method | 12106–12114 | 9 | — | `impl WorkspaceWindow` |
| `ensure_current_read_aloud_visible` | method | 8401–8447 | 47 | — | `impl WorkspaceWindow` |
| `ensure_manual_flat_file_order_seeded` | method | 19617–19637 | 21 | — | `impl WorkspaceWindow` |
| `ensure_manual_tree_order_seeded` | method | 19595–19615 | 21 | — | `impl WorkspaceWindow` |
| `ensure_note_loaded` | method | 10890–10925 | 36 | — | `impl WorkspaceWindow` |
| `enter_current_file_spotlight_scope` | method | 14583–14611 | 29 | — | `impl WorkspaceWindow` |
| `enter_sidebar_file_view` | method | 20047–20071 | 25 | — | `impl WorkspaceWindow` |
| `enter_spotlight_scope` | method | 14573–14581 | 9 | — | `impl WorkspaceWindow` |
| `estimate_read_aloud_offset` | method | 7937–7982 | 46 | — | `impl WorkspaceWindow` |
| `every_page_keeps_the_same_overlap` | fn | 39755–39783 | 29 | — | `tests` |
| `excerpt_around_ranges_to_width` | fn | 1728–1849 | 122 | — | — |
| `execute_spotlight_command` | method | 14624–14662 | 39 | — | `impl WorkspaceWindow` |
| `expand_tree_ancestors_for_file` | method | 22866–22891 | 26 | — | `impl WorkspaceWindow` |
| `expected_search_index_files` | method | 10621–10658 | 38 | — | `impl WorkspaceWindow` |
| `extend_editor_selection` | method | 11410–11432 | 23 | — | `impl WorkspaceWindow` |
| `extend_editor_selection_to_pointer` | method | 11531–11550 | 20 | — | `impl WorkspaceWindow` |
| `external_display_name_for_path` | method | 14294–14300 | 7 | — | `impl WorkspaceWindow` |
| `external_entry_needs_save_as` | fn | 1368–1381 | 14 | — | — |
| `external_entry_statuses` | method | 14221–14257 | 37 | — | `impl WorkspaceWindow` |
| `external_save_suggestion_is_cross_platform_safe` | fn | 40445–40449 | 5 | — | `tests` |
| `external_status_color` | fn | 1383–1405 | 23 | — | — |
| `external_status_control` | fn | 1415–1482 | 68 | — | — |
| `external_status_has_dot` | fn | 1407–1413 | 7 | — | — |
| `file_id_for_document` | method | 8501–8507 | 7 | — | `impl WorkspaceWindow` |
| `filter_accepts_platform_input` | method | 13521–13523 | 3 | — | `impl WorkspaceWindow` |
| `filter_bounds_for` | method | 13537–13540 | 4 | — | `impl WorkspaceWindow` |
| `filter_field` | method | 13495–13501 | 7 | — | `impl WorkspaceWindow` |
| `filter_field_mut` | method | 13503–13508 | 6 | — | `impl WorkspaceWindow` |
| `filter_match_highlights` | fn | 1647–1679 | 33 | — | — |
| `filter_utf16_for_point` | method | 13542–13576 | 35 | — | `impl WorkspaceWindow` |
| `find_accepts_platform_input` | method | 15980–15984 | 5 | — | `impl WorkspaceWindow` |
| `find_bar_columns_leave_a_usable_field_width_on_both_rows` | fn | 40114–40179 | 66 | — | `tests` |
| `find_count_label` | fn | 36854–36881 | 28 | — | — |
| `find_counter_reads_as_a_sentence_and_clamps_a_stale_index` | fn | 39560–39573 | 14 | — | `tests` |
| `find_field_slot` | fn | 755–761 | 7 | — | — |
| `find_field_text` | method | 29196–29202 | 7 | — | `impl WorkspaceWindow` |
| `find_field_text_run` | fn | 36825–36852 | 28 | — | — |
| `find_input_byte_for_point` | method | 29204–29238 | 35 | — | `impl WorkspaceWindow` |
| `find_match_outline_overlay` | fn | 38350–38430 | 81 | — | — |
| `find_match_set_is_live` | method | 16008–16018 | 11 | — | `impl WorkspaceWindow` |
| `find_match_set_is_live_for` | method | 15986–16006 | 21 | — | `impl WorkspaceWindow` |
| `find_query_mutated` | method | 15657–15670 | 14 | — | `impl WorkspaceWindow` |
| `find_regex_shaded_ranges` | fn | 36787–36823 | 37 | — | — |
| `find_regex_shaded_ranges_cover_the_metacharacters_and_honou…` | fn | 40226–40261 | 36 | — | `tests` |
| `find_replacement_edits` | method | 15851–15874 | 24 | — | `impl WorkspaceWindow` |
| `finish_activity_rail_gesture` | method | 24968–24994 | 27 | — | `impl WorkspaceWindow` |
| `finish_ime_composition` | method | 11885–11892 | 8 | — | `impl WorkspaceWindow` |
| `finish_minimap_gesture` | method | 18002–18016 | 15 | — | `impl WorkspaceWindow` |
| `finish_move_destination` | method | 12978–13016 | 39 | — | `impl WorkspaceWindow` |
| `finish_scroll_editor_to_top` | method | 28873–28893 | 21 | — | `impl WorkspaceWindow` |
| `finish_tree_drag` | method | 19860–19960 | 101 | — | `impl WorkspaceWindow` |
| `five_pages_down_and_five_pages_back_return_to_the_origin` | fn | 39699–39753 | 55 | — | `tests` |
| `flat_node_display_name` | fn | 1484–1507 | 24 | — | — |
| `flat_preview_window` | fn | 1549–1564 | 16 | — | — |
| `flat_row_height` | method | 23074–23087 | 14 | — | `impl WorkspaceWindow` |
| `flat_row_preview` | fn | 1523–1547 | 25 | — | — |
| `floating_windows_caption` | fn | 391–406 | 16 | — | — |
| `floating_windows_caption` | fn | 408–414 | 7 | — | — |
| `focus_editor_body_start` | method | 12559–12589 | 31 | — | `impl WorkspaceWindow` |
| `focus_filter` | method | 13578–13593 | 16 | — | `impl WorkspaceWindow` |
| `focus_find_field` | method | 29180–29194 | 15 | — | `impl WorkspaceWindow` |
| `focus_handle` | method | 35366–35368 | 3 | — | `impl Focusable for WorkspaceWindow` |
| `focus_mode_panel_transition` | fn | 39454–39472 | 19 | — | — |
| `follow_read_aloud_position` | method | 8509–8538 | 30 | — | `impl WorkspaceWindow` |
| `font_control` | method | 3836–3888 | 53 | — | `impl SettingsWindow` |
| `font_family_for_target` | method | 3519–3526 | 8 | — | `impl SettingsWindow` |
| `font_family_for_target` | method | 32042–32049 | 8 | — | `impl WorkspaceWindow` |
| `font_size_control` | method | 3890–3926 | 37 | — | `impl SettingsWindow` |
| `for_vault_manager` | method | 1923–1942 | 20 | pub | `impl LandingWindow` |
| `formatting_targets_editor` | method | 21577–21585 | 9 | — | `impl WorkspaceWindow` |
| `from_preference` | method | 2745–2756 | 12 | — | `impl SettingsSection` |
| `get` | method | 5847–5859 | 13 | — | `impl EditorTableMetricsCache` |
| `get_or_insert_with` | method | 5886–5924 | 39 | — | `impl EditorPreparedBlockCache` |
| `get_or_insert_with` | method | 5958–5993 | 36 | — | `impl EditorShapedLineCache` |
| `get_or_insert_with` | method | 6027–6062 | 36 | — | `impl EditorNumberShapeCache` |
| `git_auto_commit_interval_label` | fn | 1226–1233 | 8 | — | — |
| `git_history_date_label` | fn | 38774–38782 | 9 | — | — |
| `git_history_day_label` | fn | 38784–38786 | 3 | — | — |
| `gpui::{AnyElement, AnyWindowHandle, App, AppContext, Border…` | use | 84–93 | 10 | — | `gpui::{AnyElement, AnyWindowHandle, App, AppContext, BorderStyle, Bounds, ClipboardItem, Context, Corners, CursorStyle, DefiniteLength, Edges, ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable, FontWeight, HighlightStyle, Hsla, KeyDownEvent, ListAlignment, ListOffset, ListScrollEvent, ListState, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, Rgba, ScrollWheelEvent, ShapedLine, SharedString, StatefulInteractiveElement, StyledText, TextAlign, TextLayout, TextRun, Timer, UTF16Selection, WeakEntity, Window, WindowControlArea, canvas, div, fill, font, img, list, outline, prelude` |
| `handle_external_deltas` | method | 10313–10406 | 94 | — | `impl WorkspaceWindow` |
| `handle_filter_key` | method | 13717–13766 | 50 | — | `impl WorkspaceWindow` |
| `handle_find_key` | method | 15672–15727 | 56 | — | `impl WorkspaceWindow` |
| `handle_global_search_key` | method | 13082–13152 | 71 | — | `impl WorkspaceWindow` |
| `handle_rename_key` | method | 12353–12475 | 123 | — | `impl WorkspaceWindow` |
| `handle_search_key` | method | 13069–13080 | 12 | — | `impl WorkspaceWindow` |
| `handle_spell_suggestion_key` | method | 15567–15600 | 34 | — | `impl WorkspaceWindow` |
| `handle_spotlight_key` | method | 13965–14075 | 111 | — | `impl WorkspaceWindow` |
| `handle_vault_switcher_key` | method | 13238–13332 | 95 | — | `impl WorkspaceWindow` |
| `head_cut` | fn | 1752–1772 | 21 | — | `excerpt_around_ranges_to_width` |
| `history_button` | method | 28655–28683 | 29 | — | `impl WorkspaceWindow` |
| `impl Drop for WorkspaceWindow` | trait impl | 34817–34846 | 30 | — | — |
| `impl EditorBlockLayout` | impl | 5646–5650 | 5 | — | — |
| `impl EditorNumberShapeCache` | impl | 6021–6088 | 68 | — | — |
| `impl EditorPagePath` | impl | 923–932 | 10 | — | — |
| `impl EditorPreparedBlockCache` | impl | 5880–5950 | 71 | — | — |
| `impl EditorShapedLineCache` | impl | 5952–6019 | 68 | — | — |
| `impl EditorSurface` | impl | 6113–6205 | 93 | — | — |
| `impl EditorTableMetricsCache` | impl | 5846–5878 | 33 | — | — |
| `impl EditorTextLayout` | impl | 5394–5631 | 238 | — | — |
| `impl EntityInputHandler for WorkspaceWindow` | trait impl | 34848–35363 | 516 | — | — |
| `impl FileOperationKind` | impl | 5284–5302 | 19 | — | — |
| `impl Focusable for WorkspaceWindow` | trait impl | 35365–35369 | 5 | — | — |
| `impl FontSettingTarget` | impl | 2767–2776 | 10 | — | — |
| `impl LandingWindow` | impl | 1906–2342 | 437 | — | — |
| `impl PageSim` | impl | 39615–39674 | 60 | — | `tests` |
| `impl PendingEditorBlockLayout` | impl | 5717–5727 | 11 | — | — |
| `impl Render for ControlTooltip` | trait impl | 6237–6251 | 15 | — | — |
| `impl Render for EditorSurface` | trait impl | 35766–36531 | 766 | — | — |
| `impl Render for LandingWindow` | trait impl | 2344–2560 | 217 | — | — |
| `impl Render for SettingsWindow` | trait impl | 5083–5172 | 90 | — | — |
| `impl Render for TtsRenderQueueTooltip` | trait impl | 6284–6306 | 23 | — | — |
| `impl Render for WorkspaceWindow` | trait impl | 36533–36772 | 240 | — | — |
| `impl SettingsSection` | impl | 2718–2757 | 40 | — | — |
| `impl SettingsWindow` | impl | 2855–5081 | 2227 | — | — |
| `impl WorkspaceWindow` | impl | 6838–34815 | 27978 | — | — |
| `index_document` | fn | 39386–39409 | 24 | — | — |
| `index_for_position` | method | 5610–5630 | 21 | — | `impl EditorTextLayout` |
| `initialize_git_repo` | method | 18716–18737 | 22 | — | `impl WorkspaceWindow` |
| `inkvault_core::vault::model::FileObservation` | use | 41497–41497 | 1 | — | `iteration27_rename_tests::inkvault_core::vault::model` |
| `inkvault_core::{DocumentId, FileId, Revision, SourceOffset,…` | use | 94–136 | 43 | — | `inkvault_core::{DocumentId, FileId, Revision, SourceOffset, Utf16Offset, VaultRelativePath, display_map::{CodeBlockPart, DisplayMap, MarkdownTableAlignment, MarkdownTableColumns, MarkdownTableRowKind, VisualBlock, distribute_table_column_widths, inline_reveal_spans_at, visible_byte_to_source}, document::{CoordinateMapper, Document, EditOutcome, EditorAdapter, SourceTextEdit, encode_utf8, load_note_file}, external_workspace::{DocumentLanguage, ExternalEntry, ExternalFileStatus, ExternalWorkspaceSession, create_unsourced_mirror_entry, discard_external_entry, display_name_from_source, export_external_entry, export_external_entry_to, external_workspace_root, prepare_external_workspace, remove_external_entry_if_safe, reobserve_external_existence, save_external_session}, links::{LinkResolution, external_link_at, internal_link_at, resolve_wikilink}, markdown::{OutlineHeading, active_outline_index, source_line_index_at}, quick_open::{PathItem, PathItemKind}, save::{ConflictObservation, ConflictToken, ContentFingerprint, SaveBase, SaveFailure, SaveIntent, SaveRequest, SaveResult, SaveState, SaveWorker, worker::write_copy_atomic}, session::{AppSettings, DEFAULT_CODE_FONT_FAMILY, DEFAULT_EDITOR_FONT_FAMILY, DEFAULT_EDITOR_FONT_SIZE, DEFAULT_TREE_FONT_FAMILY, DEFAULT_TREE_FONT_SIZE, DEFAULT_UI_FONT_FAMILY, DEFAULT_UI_FONT_SIZE, MINIMAP_WIDTH_MAX, MINIMAP_WIDTH_MIN, MINIMAP_WIDTH_STEP, MinimapMode, RightPaneMode, SIDEBAR_DEFAULT_WIDTH, SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH, SettingsSectionPreference, ThemeModePreference, ThemeSelection, TreeSortMode, UI_ZOOM_MAX, UI_ZOOM_MIN, VaultSession, next_read_aloud_style, read_aloud_style_label, save_settings, save_vault_session}, speech::{SpeechChunkPolicy, build_speech_plan_with_policy}, vault` |
| `inkvault_search_index::{IndexCommand, IndexDocument, IndexE…` | use | 137–141 | 5 | — | `inkvault_search_index::{IndexCommand, IndexDocument, IndexExpectedDocument, IndexWriter, QueryInterpretationKind, SearchRequest, SearchScope, SearchWorker, SearchWorkerResult, keyboard_layout_alternative, query` |
| `inline_title_rename_scroll_keeps_the_caret_inside_the_clipp…` | fn | 41508–41523 | 16 | — | `iteration27_rename_tests` |
| `inline_title_styled_text` | fn | 36917–36944 | 28 | — | — |
| `insert` | method | 5861–5877 | 17 | — | `impl EditorTableMetricsCache` |
| `insert_find_text` | method | 16083–16090 | 8 | — | `impl WorkspaceWindow` |
| `install_local_plugin` | method | 3310–3362 | 53 | — | `impl SettingsWindow` |
| `install_local_theme` | method | 3085–3136 | 52 | — | `impl SettingsWindow` |
| `install_sidebar_scroll_handlers` | method | 22961–23009 | 49 | — | `impl WorkspaceWindow` |
| `invalidate_search_dispatch` | method | 14127–14137 | 11 | — | `impl WorkspaceWindow` |
| `is_markdown_path` | fn | 39550–39554 | 5 | — | — |
| `is_temporary_workspace` | method | 14210–14219 | 10 | — | `impl WorkspaceWindow` |
| `iteration27_rename_tests` | mod | 41494–41947 | 454 | — | — |
| `iteration33_table_layout_tests` | mod | 41328–41492 | 165 | — | — |
| `jump_scrollbar_from_pointer` | method | 21088–21118 | 31 | — | `impl WorkspaceWindow` |
| `jump_to_current_read_aloud_chunk` | method | 8109–8119 | 11 | — | `impl WorkspaceWindow` |
| `keep_mine` | method | 22463–22491 | 29 | — | `impl WorkspaceWindow` |
| `keep_read_aloud_plan_after_document_change` | method | 9220–9237 | 18 | — | `impl WorkspaceWindow` |
| `keystroke_attempts_edit` | method | 16708–16720 | 13 | — | `impl WorkspaceWindow` |
| `landing_action_row` | method | 2281–2341 | 61 | — | `impl LandingWindow` |
| `leave_spotlight_scope` | method | 14613–14622 | 10 | — | `impl WorkspaceWindow` |
| `len` | method | 5395–5400 | 6 | — | `impl EditorTextLayout` |
| `line_height` | method | 5402–5407 | 6 | — | `impl EditorTextLayout` |
| `list_prefix_source_positions_map_to_body_visual_column_zero` | fn | 41155–41161 | 7 | — | `tests` |
| `live_find_matches` | method | 16020–16033 | 14 | — | `impl WorkspaceWindow` |
| `live_position_for_historical_offset` | method | 18029–18056 | 28 | — | `impl WorkspaceWindow` |
| `live_temporary_edits_override_a_persisted_synced_status` | fn | 40629–40643 | 15 | — | `tests` |
| `loading_spinner_glyph` | fn | 980–995 | 16 | — | — |
| `long_tree_rename_scroll_keeps_caret_inside_viewport` | fn | 41499–41506 | 8 | — | `iteration27_rename_tests` |
| `managed_mirror_forced_base` | method | 23431–23447 | 17 | — | `impl WorkspaceWindow` |
| `mark_decorations_dirty` | method | 22718–22720 | 3 | — | `impl WorkspaceWindow` |
| `mark_session_dirty` | method | 22636–22644 | 9 | — | `impl WorkspaceWindow` |
| `markdown_formatting_document` | method | 21587–21610 | 24 | — | `impl WorkspaceWindow` |
| `marked_text_range` | method | 34968–35005 | 38 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `match_centred_char_window` | fn | 1851–1888 | 38 | — | — |
| `match_centred_window_clamps_at_the_end_of_the_value` | fn | 41284–41289 | 6 | — | `tests` |
| `match_centred_window_is_a_strict_subrange_of_the_value` | fn | 41302–41325 | 24 | — | `tests` |
| `match_centred_window_keeps_the_match_and_spends_the_slack_b…` | fn | 41249–41261 | 13 | — | `tests` |
| `match_centred_window_never_clips_the_front_of_a_long_match` | fn | 41275–41282 | 8 | — | `tests` |
| `match_centred_window_places_the_match_left_of_centre` | fn | 41263–41273 | 11 | — | `tests` |
| `match_centred_window_refuses_degenerate_inputs` | fn | 41291–41300 | 10 | — | `tests` |
| `match_row_segments` | fn | 5341–5386 | 46 | — | — |
| `maybe_auto_commit_git` | method | 18163–18189 | 27 | — | `impl WorkspaceWindow` |
| `maybe_autosave` | method | 19025–19046 | 22 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_find` | method | 16132–16165 | 34 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_git_changes` | method | 18121–18161 | 41 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_git_status` | method | 18287–18335 | 49 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_minimap` | method | 16804–16883 | 80 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_search` | method | 14829–14958 | 130 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_search_highlights` | method | 15100–15145 | 46 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_spellcheck` | method | 15186–15246 | 61 | — | `impl WorkspaceWindow` |
| `maybe_persist_decorations` | method | 22722–22780 | 59 | — | `impl WorkspaceWindow` |
| `maybe_persist_session` | method | 22646–22705 | 60 | — | `impl WorkspaceWindow` |
| `maybe_reconcile_index_health` | method | 10660–10888 | 229 | — | `impl WorkspaceWindow` |
| `measure_table_text` | fn | 35524–35564 | 41 | — | — |
| `measured_block_line_height` | fn | 39066–39096 | 31 | — | — |
| `middle_ellipsis` | fn | 1274–1285 | 12 | — | — |
| `minimap_band_geometry` | method | 17872–17886 | 15 | — | `impl WorkspaceWindow` |
| `minimap_band_scale` | method | 17847–17855 | 9 | — | `impl WorkspaceWindow` |
| `minimap_bottom_padding_units` | method | 17010–17021 | 12 | — | `impl WorkspaceWindow` |
| `minimap_effective_max_columns` | method | 16885–16891 | 7 | — | `impl WorkspaceWindow` |
| `minimap_pointer_ratio` | method | 17894–17898 | 5 | — | `impl WorkspaceWindow` |
| `minimap_scroll_progress` | method | 16996–17008 | 13 | — | `impl WorkspaceWindow` |
| `minimap_should_reserve` | method | 16893–16914 | 22 | — | `impl WorkspaceWindow` |
| `minimap_total_rows` | method | 17888–17892 | 5 | — | `impl WorkspaceWindow` |
| `minimap_viewport_rows` | method | 16916–16994 | 79 | — | `impl WorkspaceWindow` |
| `minimap_wheel_accelerates_and_preserves_native_scroll_direc…` | fn | 40558–40563 | 6 | — | `tests` |
| `minimap_wheel_scroll_distance` | fn | 1105–1107 | 3 | — | — |
| `minimize_read_aloud_panel` | method | 8101–8107 | 7 | — | `impl WorkspaceWindow` |
| `move_filter_caret` | method | 13677–13679 | 3 | — | `impl WorkspaceWindow` |
| `move_filter_caret_to_edge` | method | 13681–13684 | 4 | — | `impl WorkspaceWindow` |
| `move_global_search_selection` | method | 14085–14104 | 20 | — | `impl WorkspaceWindow` |
| `move_read_aloud` | method | 9115–9149 | 35 | — | `impl WorkspaceWindow` |
| `move_search_input_caret` | method | 13819–13843 | 25 | — | `impl WorkspaceWindow` |
| `move_search_input_caret_to_edge` | method | 13845–13860 | 16 | — | `impl WorkspaceWindow` |
| `move_tab_by` | method | 22233–22251 | 19 | — | `impl WorkspaceWindow` |
| `move_vertical_caret_visual` | method | 12219–12292 | 74 | — | `impl WorkspaceWindow` |
| `nav_item` | method | 3808–3834 | 27 | — | `impl SettingsWindow` |
| `navigate_find_match` | method | 16270–16320 | 51 | — | `impl WorkspaceWindow` |
| `navigate_history` | method | 11031–11069 | 39 | — | `impl WorkspaceWindow` |
| `navigate_to_file` | method | 10927–10977 | 51 | — | `impl WorkspaceWindow` |
| `new` | method | 1907–1921 | 15 | pub | `impl LandingWindow` |
| `new` | method | 2856–2922 | 67 | pub | `impl SettingsWindow` |
| `new` | method | 6114–6131 | 18 | — | `impl EditorSurface` |
| `new` | method | 6839–7234 | 396 | pub | `impl WorkspaceWindow` |
| `new_folder_button` | method | 26696–26724 | 29 | — | `impl WorkspaceWindow` |
| `new_note_button` | method | 26666–26694 | 29 | — | `impl WorkspaceWindow` |
| `next_char_boundary` | fn | 38649–38655 | 7 | — | — |
| `next_git_auto_commit_interval` | fn | 1235–1244 | 10 | — | — |
| `next_stamp` | method | 5881–5884 | 4 | — | `impl EditorPreparedBlockCache` |
| `next_stamp` | method | 5953–5956 | 4 | — | `impl EditorShapedLineCache` |
| `next_stamp` | method | 6022–6025 | 4 | — | `impl EditorNumberShapeCache` |
| `normalize_editor_paste_text` | fn | 1615–1620 | 6 | — | — |
| `normalize_rename_stem` | fn | 39478–39480 | 3 | — | — |
| `normalized_search_input_utf16_range` | method | 13349–13355 | 7 | — | `impl WorkspaceWindow` |
| `normalized_vault_switcher_utf16_range` | method | 13158–13164 | 7 | — | `impl WorkspaceWindow` |
| `offset_at` | method | 39626–39645 | 20 | — | `impl PageSim` |
| `on_close_tab` | method | 22327–22332 | 6 | — | `impl WorkspaceWindow` |
| `on_copy` | method | 21976–21993 | 18 | — | `impl WorkspaceWindow` |
| `on_cut` | method | 21994–22011 | 18 | — | `impl WorkspaceWindow` |
| `on_find_in_file` | method | 16509–16511 | 3 | — | `impl WorkspaceWindow` |
| `on_insert_separator` | method | 21763–21765 | 3 | — | `impl WorkspaceWindow` |
| `on_keep_mine` | method | 22493–22495 | 3 | — | `impl WorkspaceWindow` |
| `on_key_down` | method | 11552–11863 | 312 | — | `impl WorkspaceWindow` |
| `on_new_folder` | method | 22363–22367 | 5 | — | `impl WorkspaceWindow` |
| `on_new_note` | method | 22358–22362 | 5 | — | `impl WorkspaceWindow` |
| `on_next_tab` | method | 22334–22336 | 3 | — | `impl WorkspaceWindow` |
| `on_open_link` | method | 16494–16507 | 14 | — | `impl WorkspaceWindow` |
| `on_open_settings` | method | 16528–16530 | 3 | — | `impl WorkspaceWindow` |
| `on_open_vault` | method | 19591–19593 | 3 | — | `impl WorkspaceWindow` |
| `on_open_vault_manager` | method | 16532–16539 | 8 | — | `impl WorkspaceWindow` |
| `on_paste` | method | 22012–22029 | 18 | — | `impl WorkspaceWindow` |
| `on_paste_plain_text` | method | 22030–22050 | 21 | — | `impl WorkspaceWindow` |
| `on_previous_tab` | method | 22338–22340 | 3 | — | `impl WorkspaceWindow` |
| `on_quick_open` | method | 21403–21430 | 28 | — | `impl WorkspaceWindow` |
| `on_read_aloud_next` | method | 9260–9262 | 3 | — | `impl WorkspaceWindow` |
| `on_read_aloud_next_paragraph` | method | 9271–9278 | 8 | — | `impl WorkspaceWindow` |
| `on_read_aloud_previous` | method | 9252–9259 | 8 | — | `impl WorkspaceWindow` |
| `on_read_aloud_previous_paragraph` | method | 9263–9270 | 8 | — | `impl WorkspaceWindow` |
| `on_redo` | method | 21568–21575 | 8 | — | `impl WorkspaceWindow` |
| `on_reload_disk` | method | 22522–22524 | 3 | — | `impl WorkspaceWindow` |
| `on_rename_selected` | method | 13058–13067 | 10 | — | `impl WorkspaceWindow` |
| `on_save_copy` | method | 22560–22562 | 3 | — | `impl WorkspaceWindow` |
| `on_save_note` | method | 21506–21558 | 53 | — | `impl WorkspaceWindow` |
| `on_search_all` | method | 21456–21458 | 3 | — | `impl WorkspaceWindow` |
| `on_select_all` | method | 22051–22070 | 20 | — | `impl WorkspaceWindow` |
| `on_stop_read_aloud` | method | 9279–9281 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_bold` | method | 21716–21718 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_code_block` | method | 21742–21749 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_editor_focus` | method | 20122–20129 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_find_replace` | method | 16513–16526 | 14 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_1` | method | 21751–21753 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_2` | method | 21755–21757 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_3` | method | 21759–21761 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_inline_code` | method | 21733–21740 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_italic` | method | 21720–21722 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_read_aloud` | method | 9244–9251 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_read_aloud_follow` | method | 9282–9289 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_sidebar` | method | 20131–20133 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_strikethrough` | method | 21724–21731 | 8 | — | `impl WorkspaceWindow` |
| `on_tree_click` | method | 11209–11239 | 31 | — | `impl WorkspaceWindow` |
| `on_tree_double_click` | method | 11256–11271 | 16 | — | `impl WorkspaceWindow` |
| `on_undo` | method | 21560–21567 | 8 | — | `impl WorkspaceWindow` |
| `on_zoom_in` | method | 16541–16545 | 5 | — | `impl WorkspaceWindow` |
| `on_zoom_out` | method | 16547–16551 | 5 | — | `impl WorkspaceWindow` |
| `on_zoom_reset` | method | 16553–16557 | 5 | — | `impl WorkspaceWindow` |
| `open_context_menu` | method | 11273–11279 | 7 | — | `impl WorkspaceWindow` |
| `open_empty_tab` | method | 10984–10996 | 13 | — | `impl WorkspaceWindow` |
| `open_find_in_file` | method | 15613–15622 | 10 | — | `impl WorkspaceWindow` |
| `open_find_replace` | method | 15624–15635 | 12 | — | `impl WorkspaceWindow` |
| `open_known_vault` | method | 20428–20435 | 8 | — | `impl WorkspaceWindow` |
| `open_link_at` | method | 16438–16492 | 55 | — | `impl WorkspaceWindow` |
| `open_path` | method | 1965–2024 | 60 | — | `impl LandingWindow` |
| `open_path_in_new_window` | method | 2054–2065 | 12 | — | `impl LandingWindow` |
| `open_plugin_command_picker_or_run` | method | 9317–9353 | 37 | — | `impl WorkspaceWindow` |
| `open_read_aloud_panel` | method | 8077–8082 | 6 | — | `impl WorkspaceWindow` |
| `open_read_aloud_settings` | method | 8121–8126 | 6 | — | `impl WorkspaceWindow` |
| `open_settings` | method | 20452–20477 | 26 | — | `impl WorkspaceWindow` |
| `open_system_external_vault` | method | 2039–2052 | 14 | — | `impl LandingWindow` |
| `open_tree_context_menu` | method | 11281–11295 | 15 | — | `impl WorkspaceWindow` |
| `open_vault` | method | 2026–2037 | 12 | — | `impl LandingWindow` |
| `open_vault_manager` | method | 20437–20450 | 14 | — | `impl WorkspaceWindow` |
| `ordered_activity_rail_plugin_commands` | method | 24908–24934 | 27 | — | `impl WorkspaceWindow` |
| `ordered_activity_rail_system_keys` | method | 24897–24906 | 10 | — | `impl WorkspaceWindow` |
| `ordered_visible_activity_rail_keys` | fn | 1041–1054 | 14 | — | — |
| `page_control` | method | 28231–28279 | 49 | — | `impl WorkspaceWindow` |
| `page_down` | method | 39660–39673 | 14 | — | `impl PageSim` |
| `page_editor_viewport` | method | 17405–17471 | 67 | — | `impl WorkspaceWindow` |
| `page_frame_lags` | fn | 39687–39697 | 11 | — | `tests` |
| `page_frame_steps` | fn | 39911–39920 | 10 | — | `tests` |
| `page_sim` | fn | 39676–39685 | 10 | — | `tests` |
| `paste_editor_clipboard` | method | 21906–21916 | 11 | — | `impl WorkspaceWindow` |
| `paste_editor_clipboard_inner` | method | 21923–21957 | 35 | — | `impl WorkspaceWindow` |
| `paste_editor_clipboard_literal` | method | 21918–21921 | 4 | — | `impl WorkspaceWindow` |
| `paste_filter_clipboard` | method | 13785–13793 | 9 | — | `impl WorkspaceWindow` |
| `paste_find_clipboard` | method | 16035–16049 | 15 | — | `impl WorkspaceWindow` |
| `paste_rename_clipboard` | method | 12500–12510 | 11 | — | `impl WorkspaceWindow` |
| `paste_search_input_clipboard` | method | 21890–21896 | 7 | — | `impl WorkspaceWindow` |
| `paste_vault_switcher_clipboard` | method | 21846–21854 | 9 | — | `impl WorkspaceWindow` |
| `path_is_within` | fn | 39474–39476 | 3 | — | — |
| `pause_read_aloud_clock` | method | 7914–7922 | 9 | — | `impl WorkspaceWindow` |
| `paused_read_aloud_position_is_frozen_at_the_pause` | fn | 41545–41563 | 19 | — | `iteration27_rename_tests` |
| `persist_app_settings` | method | 20000–20010 | 11 | — | `impl WorkspaceWindow` |
| `persist_vault_metadata` | method | 19962–19970 | 9 | — | `impl WorkspaceWindow` |
| `persist_vault_presentation` | method | 19972–19998 | 27 | — | `impl WorkspaceWindow` |
| `place_manual_flat_file_path_after` | method | 19764–19798 | 35 | — | `impl WorkspaceWindow` |
| `place_manual_tree_path_after` | method | 19710–19762 | 53 | — | `impl WorkspaceWindow` |
| `plain_editor_paste_preserves_blank_lines_and_only_normalize…` | fn | 40367–40373 | 7 | — | `tests` |
| `platform_edit_applied` | method | 11912–11936 | 25 | — | `impl WorkspaceWindow` |
| `platform_text_input_prefers_nonempty_editor_selection_over_…` | fn | 41143–41153 | 11 | — | `tests` |
| `platform_utf16_boundary_adapter_only_repairs_surrogate_split` | fn | 40461–40479 | 19 | — | `tests` |
| `plugin_manifest_color` | fn | 5174–5188 | 15 | — | — |
| `plugin_transform_preflight` | method | 9291–9315 | 25 | — | `impl WorkspaceWindow` |
| `plugin_tts_backend` | method | 7620–7641 | 22 | — | `impl WorkspaceWindow` |
| `pointer_cell` | fn | 40979–40993 | 15 | — | `tests` |
| `pointer_cell_for_point` | fn | 38242–38265 | 24 | — | — |
| `pointer_cell_horizontal_distance` | fn | 38267–38280 | 14 | — | — |
| `pointer_row` | fn | 40968–40977 | 10 | — | `tests` |
| `pointer_row_vertical_distance` | fn | 38305–38316 | 12 | — | — |
| `position_for_index` | method | 5418–5430 | 13 | — | `impl EditorTextLayout` |
| `preference` | method | 2732–2743 | 12 | — | `impl SettingsSection` |
| `prefetch_read_aloud_following` | method | 8617–8641 | 25 | — | `impl WorkspaceWindow` |
| `prepare_editor_surface` | method | 28926–29094 | 169 | — | `impl WorkspaceWindow` |
| `prepare_search_result_rows` | method | 26950–27000 | 51 | — | `impl WorkspaceWindow` |
| `preview_default_theme` | method | 3016–3022 | 7 | — | `impl SettingsWindow` |
| `preview_theme_mode` | method | 2983–2996 | 14 | — | `impl SettingsWindow` |
| `preview_theme_variant` | method | 2998–3014 | 17 | — | `impl SettingsWindow` |
| `previous_char_boundary` | fn | 38640–38647 | 8 | — | — |
| `progress_message` | method | 5294–5301 | 8 | — | `impl FileOperationKind` |
| `projection_generation` | method | 6133–6143 | 11 | — | `impl EditorSurface` |
| `prune` | method | 5934–5949 | 16 | — | `impl EditorPreparedBlockCache` |
| `prune` | method | 6003–6018 | 16 | — | `impl EditorShapedLineCache` |
| `prune` | method | 6072–6087 | 16 | — | `impl EditorNumberShapeCache` |
| `prune_unreferenced_clean_documents` | method | 22594–22602 | 9 | — | `impl WorkspaceWindow` |
| `publish_plugin_catalog` | method | 3138–3149 | 12 | — | `impl SettingsWindow` |
| `queue_active_caret_reveal_after_layout` | method | 11976–11996 | 21 | — | `impl WorkspaceWindow` |
| `queue_managed_mirror_flush` | method | 23449–23452 | 4 | — | `impl WorkspaceWindow` |
| `queue_read_aloud_window` | method | 8603–8615 | 13 | — | `impl WorkspaceWindow` |
| `queue_save` | method | 19048–19097 | 50 | — | `impl WorkspaceWindow` |
| `rail_button` | method | 31049–31102 | 54 | — | `impl WorkspaceWindow` |
| `rail_flat_files_button` | method | 26457–26472 | 16 | — | `impl WorkspaceWindow` |
| `rail_git_changes_button` | method | 26474–26489 | 16 | — | `impl WorkspaceWindow` |
| `rail_open_vault_button` | method | 26434–26455 | 22 | — | `impl WorkspaceWindow` |
| `rail_plugin_button` | method | 26491–26542 | 52 | — | `impl WorkspaceWindow` |
| `rail_plugin_overflow_button` | method | 26544–26590 | 47 | — | `impl WorkspaceWindow` |
| `rail_read_aloud_button` | method | 26067–26081 | 15 | — | `impl WorkspaceWindow` |
| `rail_search_button` | method | 26046–26065 | 20 | — | `impl WorkspaceWindow` |
| `rail_section_divider` | fn | 492–506 | 15 | — | — |
| `range_row_rects` | method | 5526–5608 | 83 | — | `impl EditorTextLayout` |
| `read_aloud_backend_from_settings` | method | 7643–7656 | 14 | — | `impl WorkspaceWindow` |
| `read_aloud_buffer_debug_line` | method | 8175–8243 | 69 | — | `impl WorkspaceWindow` |
| `read_aloud_buffer_state_color` | method | 8245–8254 | 10 | — | `impl WorkspaceWindow` |
| `read_aloud_elapsed_in_chunk` | method | 7893–7905 | 13 | — | `impl WorkspaceWindow` |
| `read_aloud_highlight_follows_the_plan_and_an_explicitly_acc…` | fn | 40565–40627 | 63 | — | `tests` |
| `read_aloud_highlight_for_revision` | fn | 38933–38953 | 21 | — | — |
| `read_aloud_highlights` | method | 9198–9218 | 21 | — | `impl WorkspaceWindow` |
| `read_aloud_is_audible` | method | 8467–8480 | 14 | — | `impl WorkspaceWindow` |
| `read_aloud_offset_in_chunk` | fn | 39426–39442 | 17 | — | — |
| `read_aloud_position` | fn | 39444–39452 | 9 | — | — |
| `read_aloud_recording_debug_line` | method | 8297–8347 | 51 | — | `impl WorkspaceWindow` |
| `read_aloud_render_count` | method | 8967–8970 | 4 | — | `impl WorkspaceWindow` |
| `read_aloud_render_queue_lines` | method | 8972–9001 | 30 | — | `impl WorkspaceWindow` |
| `read_aloud_running_anchor` | method | 7907–7912 | 6 | — | `impl WorkspaceWindow` |
| `read_aloud_segment_state_color` | method | 8256–8265 | 10 | — | `impl WorkspaceWindow` |
| `read_aloud_session_active` | method | 8482–8499 | 18 | — | `impl WorkspaceWindow` |
| `read_aloud_status_label` | method | 8156–8173 | 18 | — | `impl WorkspaceWindow` |
| `read_aloud_targets_active_document` | method | 8449–8465 | 17 | — | `impl WorkspaceWindow` |
| `read_aloud_timeline_bucket_color` | method | 8267–8295 | 29 | — | `impl WorkspaceWindow` |
| `rebase_source_ranges_after_edit` | fn | 1566–1606 | 41 | — | — |
| `rebase_spellcheck_cache_after_edit` | method | 11894–11910 | 17 | — | `impl WorkspaceWindow` |
| `reconcile_manual_created_paths` | method | 19800–19826 | 27 | — | `impl WorkspaceWindow` |
| `record_editor_page_target` | method | 17745–17790 | 46 | — | `impl WorkspaceWindow` |
| `record_plugin_fault` | method | 9594–9603 | 10 | — | `impl WorkspaceWindow` |
| `refresh_external_quick_open_items` | method | 14340–14375 | 36 | — | `impl WorkspaceWindow` |
| `refresh_global_search_fast` | method | 14529–14571 | 43 | — | `impl WorkspaceWindow` |
| `refresh_read_aloud_after_document_change` | method | 9160–9196 | 37 | — | `impl WorkspaceWindow` |
| `refresh_spotlight_fast` | method | 14377–14527 | 151 | — | `impl WorkspaceWindow` |
| `reindex_vault_deltas` | method | 10408–10619 | 212 | — | `impl WorkspaceWindow` |
| `relative_modified_label` | fn | 1287–1306 | 20 | — | — |
| `release_filter_fields` | method | 13595–13604 | 10 | — | `impl WorkspaceWindow` |
| `reload_disk` | method | 22497–22520 | 24 | — | `impl WorkspaceWindow` |
| `reload_document_preserving_view` | method | 10227–10275 | 49 | — | `impl WorkspaceWindow` |
| `reload_plugin_catalog` | method | 9365–9433 | 69 | — | `impl WorkspaceWindow` |
| `reload_themes` | method | 3060–3083 | 24 | — | `impl SettingsWindow` |
| `remember_section` | method | 3580–3599 | 20 | — | `impl SettingsWindow` |
| `remove_external_entry_now` | method | 23332–23371 | 40 | — | `impl WorkspaceWindow` |
| `remove_recent_vault` | method | 2067–2083 | 17 | — | `impl LandingWindow` |
| `remove_vault_metadata_path_prefix` | method | 19679–19708 | 30 | — | `impl WorkspaceWindow` |
| `rename_cursor_for_position` | fn | 38457–38470 | 14 | — | — |
| `rename_delete_selection_handles_reverse_selection` | fn | 40451–40459 | 9 | — | `tests` |
| `rename_double_click_word_range_is_utf8_safe_and_reaches_fir…` | fn | 41163–41169 | 7 | — | `tests` |
| `rename_edit` | fn | 40354–40365 | 12 | — | `tests` |
| `rename_finish_pointer_selection` | fn | 38589–38595 | 7 | — | — |
| `rename_finish_selection` | fn | 38579–38587 | 9 | — | — |
| `rename_lane_width` | fn | 39491–39505 | 15 | — | — |
| `rename_normalization_trims_only_outer_unicode_whitespace` | fn | 40375–40381 | 7 | — | `tests` |
| `rename_prepare_selection` | fn | 38571–38577 | 7 | — | — |
| `rename_scroll_offset` | fn | 39482–39489 | 8 | — | — |
| `rename_selection_range` | fn | 38565–38569 | 5 | — | — |
| `rename_selection_replacement_is_utf8_safe_and_collapses_to_…` | fn | 40383–40398 | 16 | — | `tests` |
| `rename_target_preserves_file_extension_but_not_folder_suffi…` | fn | 41804–41814 | 11 | — | `iteration27_rename_tests` |
| `rename_target_relative_path` | fn | 39507–39521 | 15 | — | — |
| `rename_word_class` | fn | 38479–38487 | 9 | — | — |
| `rename_word_range` | fn | 38489–38527 | 39 | — | — |
| `render` | method | 2345–2559 | 215 | — | `impl Render for LandingWindow` |
| `render` | method | 5084–5171 | 88 | — | `impl Render for SettingsWindow` |
| `render` | method | 6238–6250 | 13 | — | `impl Render for ControlTooltip` |
| `render` | method | 6285–6305 | 21 | — | `impl Render for TtsRenderQueueTooltip` |
| `render` | method | 35767–36530 | 764 | — | `impl Render for EditorSurface` |
| `render` | method | 36534–36771 | 238 | — | `impl Render for WorkspaceWindow` |
| `render_activity_rail` | method | 31003–31047 | 45 | — | `impl WorkspaceWindow` |
| `render_activity_rail_plugin_overflow` | method | 26592–26664 | 73 | — | `impl WorkspaceWindow` |
| `render_conflict_banner` | method | 29899–29956 | 58 | — | `impl WorkspaceWindow` |
| `render_context_menu` | method | 33827–34496 | 670 | — | `impl WorkspaceWindow` |
| `render_document_breadcrumbs` | method | 27526–27684 | 159 | — | `impl WorkspaceWindow` |
| `render_document_more_control` | method | 28025–28053 | 29 | — | `impl WorkspaceWindow` |
| `render_editor` | method | 29096–29178 | 83 | — | `impl WorkspaceWindow` |
| `render_editor_block` | fn | 37232–38168 | 937 | — | — |
| `render_editor_focus_control` | method | 28281–28304 | 24 | — | `impl WorkspaceWindow` |
| `render_editor_page_controls` | method | 28210–28229 | 20 | — | `impl WorkspaceWindow` |
| `render_editor_surface_scrollbar` | fn | 35708–35764 | 57 | — | — |
| `render_external_close_prompt` | method | 34498–34644 | 147 | — | `impl WorkspaceWindow` |
| `render_file_tooltip_overlay` | method | 20289–20415 | 127 | — | `impl WorkspaceWindow` |
| `render_filter_field` | method | 25040–25227 | 188 | — | `impl WorkspaceWindow` |
| `render_find_field` | method | 29297–29424 | 128 | — | `impl WorkspaceWindow` |
| `render_find_in_file` | method | 29426–29897 | 472 | — | `impl WorkspaceWindow` |
| `render_flat_files` | method | 24086–24580 | 495 | — | `impl WorkspaceWindow` |
| `render_font_picker` | method | 32142–32282 | 141 | — | `impl WorkspaceWindow` |
| `render_git_changes_sidebar` | method | 24582–24831 | 250 | — | `impl WorkspaceWindow` |
| `render_git_history_popup` | method | 28306–28653 | 348 | — | `impl WorkspaceWindow` |
| `render_git_navigation_controls` | method | 28055–28120 | 66 | — | `impl WorkspaceWindow` |
| `render_git_rename_prompt` | method | 34646–34793 | 148 | — | `impl WorkspaceWindow` |
| `render_git_sidebar_callout` | method | 24833–24895 | 63 | — | `impl WorkspaceWindow` |
| `render_global_search` | method | 27088–27524 | 437 | — | `impl WorkspaceWindow` |
| `render_inline_title_block` | fn | 36946–37230 | 285 | — | — |
| `render_notice` | method | 34795–34814 | 20 | — | `impl WorkspaceWindow` |
| `render_outline_pane` | method | 25602–25718 | 117 | — | `impl WorkspaceWindow` |
| `render_plugin_command_picker` | method | 33107–33331 | 225 | — | `impl WorkspaceWindow` |
| `render_read_aloud_document_change_prompt` | method | 30701–30790 | 90 | — | `impl WorkspaceWindow` |
| `render_read_aloud_launch_panel` | method | 29958–30599 | 642 | — | `impl WorkspaceWindow` |
| `render_read_aloud_sidebar` | method | 26083–26432 | 350 | — | `impl WorkspaceWindow` |
| `render_recent_vaults` | method | 2176–2279 | 104 | — | `impl LandingWindow` |
| `render_right_pane` | method | 25396–25488 | 93 | — | `impl WorkspaceWindow` |
| `render_right_pane_body` | method | 25513–25527 | 15 | — | `impl WorkspaceWindow` |
| `render_right_pane_header` | method | 25490–25511 | 22 | — | `impl WorkspaceWindow` |
| `render_right_pane_switcher` | method | 25804–25824 | 21 | — | `impl WorkspaceWindow` |
| `render_scrollbar` | method | 21330–21402 | 73 | — | `impl WorkspaceWindow` |
| `render_search_correction_strip` | method | 26825–26910 | 86 | — | `impl WorkspaceWindow` |
| `render_search_stats_strip` | method | 26912–26948 | 37 | — | `impl WorkspaceWindow` |
| `render_settings_content` | method | 32374–33105 | 732 | — | `impl WorkspaceWindow` |
| `render_settings_overlay` | method | 33615–33756 | 142 | — | `impl WorkspaceWindow` |
| `render_sidebar` | method | 25229–25394 | 166 | — | `impl WorkspaceWindow` |
| `render_sidebar_filter` | method | 25024–25038 | 15 | — | `impl WorkspaceWindow` |
| `render_spell_suggestion_menu` | method | 33758–33825 | 68 | — | `impl WorkspaceWindow` |
| `render_spotlight` | method | 31286–31768 | 483 | — | `impl WorkspaceWindow` |
| `render_spotlight_content_row` | method | 31179–31274 | 96 | — | `impl WorkspaceWindow` |
| `render_spotlight_row` | method | 31104–31177 | 74 | — | `impl WorkspaceWindow` |
| `render_spotlight_section_header` | method | 31276–31284 | 9 | — | `impl WorkspaceWindow` |
| `render_standalone_font_picker` | method | 3601–3744 | 144 | — | `impl SettingsWindow` |
| `render_status` | method | 30869–31001 | 133 | — | `impl WorkspaceWindow` |
| `render_tabbar` | method | 27799–28023 | 225 | — | `impl WorkspaceWindow` |
| `render_topbar` | method | 27686–27797 | 112 | — | `impl WorkspaceWindow` |
| `render_transform_preview` | method | 33333–33613 | 281 | — | `impl WorkspaceWindow` |
| `render_tree` | method | 23562–24084 | 523 | — | `impl WorkspaceWindow` |
| `render_tts_consent_overlay` | method | 30601–30699 | 99 | — | `impl WorkspaceWindow` |
| `render_vault_manager_context_menu` | method | 2085–2162 | 78 | — | `impl LandingWindow` |
| `render_vault_switcher` | method | 31854–32040 | 187 | — | `impl WorkspaceWindow` |
| `render_vault_switcher_search_field` | method | 31770–31852 | 83 | — | `impl WorkspaceWindow` |
| `reobserve_external_existence_if_stale` | method | 14259–14292 | 34 | — | `impl WorkspaceWindow` |
| `reorder_activity_rail_item` | method | 24996–25022 | 27 | — | `impl WorkspaceWindow` |
| `reordered_activity_rail_preference` | fn | 1056–1103 | 48 | — | — |
| `replace_active_find_match` | method | 15729–15759 | 31 | — | `impl WorkspaceWindow` |
| `replace_active_find_match_and_navigate` | method | 15761–15818 | 58 | — | `impl WorkspaceWindow` |
| `replace_all_find_matches` | method | 15827–15849 | 23 | — | `impl WorkspaceWindow` |
| `replace_and_mark_text_in_range` | method | 35105–35199 | 95 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `replace_filter_text` | method | 13686–13698 | 13 | — | `impl WorkspaceWindow` |
| `replace_find_text` | method | 16092–16115 | 24 | — | `impl WorkspaceWindow` |
| `replace_rename_selection` | fn | 38607–38617 | 11 | — | — |
| `replace_search_input_text` | method | 13892–13943 | 52 | — | `impl WorkspaceWindow` |
| `replace_spelling` | method | 15526–15565 | 40 | — | `impl WorkspaceWindow` |
| `replace_text_in_range` | method | 35032–35103 | 72 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `replace_vault_switcher_text` | method | 13189–13236 | 48 | — | `impl WorkspaceWindow` |
| `replacement_summary` | fn | 36883–36906 | 24 | — | — |
| `request_animated_editor_scroll` | method | 17226–17237 | 12 | — | `impl WorkspaceWindow` |
| `request_animated_editor_scroll_centred` | method | 17268–17276 | 9 | — | `impl WorkspaceWindow` |
| `request_animated_editor_scroll_to_offset` | method | 17239–17266 | 28 | — | `impl WorkspaceWindow` |
| `request_close_other_tabs` | method | 22122–22139 | 18 | — | `impl WorkspaceWindow` |
| `request_close_tab` | method | 22253–22302 | 50 | — | `impl WorkspaceWindow` |
| `request_close_tabs` | method | 22153–22191 | 39 | — | `impl WorkspaceWindow` |
| `request_close_tabs_to_the_right` | method | 22141–22151 | 11 | — | `impl WorkspaceWindow` |
| `request_context_menu_spelling` | method | 15383–15416 | 34 | — | `impl WorkspaceWindow` |
| `request_editor_scroll_tween` | method | 17278–17295 | 18 | — | `impl WorkspaceWindow` |
| `request_external_observation` | method | 10184–10200 | 17 | — | `impl WorkspaceWindow` |
| `request_flat_previews` | method | 23089–23178 | 90 | — | `impl WorkspaceWindow` |
| `request_git_commit` | method | 18783–18835 | 53 | — | `impl WorkspaceWindow` |
| `request_git_history` | method | 18861–18902 | 42 | — | `impl WorkspaceWindow` |
| `request_git_preview` | method | 18915–18964 | 50 | — | `impl WorkspaceWindow` |
| `request_outline_center` | method | 20562–20569 | 8 | — | `impl WorkspaceWindow` |
| `request_remove_external_entry` | method | 23373–23394 | 22 | — | `impl WorkspaceWindow` |
| `request_sidebar_reveal_for_active_file` | method | 22893–22913 | 21 | — | `impl WorkspaceWindow` |
| `request_spell_suggestions` | method | 15349–15381 | 33 | — | `impl WorkspaceWindow` |
| `request_vault_switch` | method | 19379–19470 | 92 | — | `impl WorkspaceWindow` |
| `reset_caret_blink` | method | 7557–7560 | 4 | — | `impl WorkspaceWindow` |
| `reset_font_family` | method | 3554–3556 | 3 | — | `impl SettingsWindow` |
| `reset_font_size` | method | 3558–3567 | 10 | — | `impl SettingsWindow` |
| `reset_git_view_for_navigation` | method | 18094–18112 | 19 | — | `impl WorkspaceWindow` |
| `reset_minimap_for_navigation` | method | 16770–16778 | 9 | — | `impl WorkspaceWindow` |
| `reset_read_aloud_clock` | method | 7924–7935 | 12 | — | `impl WorkspaceWindow` |
| `resolve_find_reveal_anchor` | method | 16231–16253 | 23 | — | `impl WorkspaceWindow` |
| `restore_active_view_state` | method | 11159–11207 | 49 | — | `impl WorkspaceWindow` |
| `restore_git_preview` | method | 18966–19023 | 58 | — | `impl WorkspaceWindow` |
| `restore_git_rename_edit` | method | 18739–18754 | 16 | — | `impl WorkspaceWindow` |
| `restore_pending_flat_scroll` | method | 23194–23206 | 13 | — | `impl WorkspaceWindow` |
| `restore_pending_tree_scroll` | method | 23180–23192 | 13 | — | `impl WorkspaceWindow` |
| `revalidate_active_document_on_activation` | method | 10202–10225 | 24 | — | `impl WorkspaceWindow` |
| `revalidate_loaded_documents_from_hints` | method | 10277–10311 | 35 | — | `impl WorkspaceWindow` |
| `reveal_active_caret` | method | 12116–12217 | 102 | — | `impl WorkspaceWindow` |
| `reveal_editor_source_offset` | method | 16388–16413 | 26 | — | `impl WorkspaceWindow` |
| `reveal_find_match` | method | 16322–16339 | 18 | — | `impl WorkspaceWindow` |
| `reveal_in_file_manager` | method | 13041–13056 | 16 | — | `impl WorkspaceWindow` |
| `reveal_pending_flat_file` | method | 23056–23072 | 17 | — | `impl WorkspaceWindow` |
| `reveal_pending_tree_file` | method | 23034–23054 | 21 | — | `impl WorkspaceWindow` |
| `reveal_read_aloud_file` | method | 8573–8601 | 29 | — | `impl WorkspaceWindow` |
| `reveal_search_results_page_when_visible` | method | 27002–27029 | 28 | — | `impl WorkspaceWindow` |
| `reveal_selected_search_result` | method | 27048–27065 | 18 | — | `impl WorkspaceWindow` |
| `reveal_spoken_document` | method | 8540–8571 | 32 | — | `impl WorkspaceWindow` |
| `rewrite_vault_metadata_path_prefix` | method | 19639–19677 | 39 | — | `impl WorkspaceWindow` |
| `rewritten_relative_path` | fn | 39537–39548 | 12 | — | — |
| `right_pane_content` | method | 25529–25533 | 5 | — | `impl WorkspaceWindow` |
| `right_pane_mode_button` | method | 25826–25854 | 29 | — | `impl WorkspaceWindow` |
| `right_pane_outline` | method | 25535–25581 | 47 | — | `impl WorkspaceWindow` |
| `right_pane_resize_owns_cursor` | method | 20597–20601 | 5 | — | `impl WorkspaceWindow` |
| `right_pane_visible` | method | 20527–20536 | 10 | — | `impl WorkspaceWindow` |
| `row_bounds` | fn | 40995–41003 | 9 | — | `tests` |
| `rows` | method | 39647–39658 | 12 | — | `impl PageSim` |
| `run_plugin_command` | method | 9435–9483 | 49 | — | `impl WorkspaceWindow` |
| `run_plugin_command_from_settings` | method | 3151–3166 | 16 | — | `impl SettingsWindow` |
| `same_numeric_tree_version_does_not_reuse_projection_for_a_n…` | fn | 41840–41885 | 46 | — | `iteration27_rename_tests` |
| `sanitize_save_suggestion` | fn | 38619–38638 | 20 | — | — |
| `save_copy` | method | 22526–22558 | 33 | — | `impl WorkspaceWindow` |
| `scaled_ui_text_px` | fn | 38884–38886 | 3 | — | — |
| `schedule_decorations_write` | method | 22707–22716 | 10 | — | `impl WorkspaceWindow` |
| `schedule_git_status_refresh` | method | 18114–18119 | 6 | — | `impl WorkspaceWindow` |
| `schedule_session_write` | method | 22627–22634 | 8 | — | `impl WorkspaceWindow` |
| `scroll_editor_from_minimap_wheel` | method | 17377–17403 | 27 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_bottom` | method | 28895–28924 | 30 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_list_offset` | method | 17043–17064 | 22 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_source_line` | method | 17023–17041 | 19 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_source_line_centred` | method | 17066–17094 | 29 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_top` | method | 28803–28871 | 69 | — | `impl WorkspaceWindow` |
| `scroll_to_active_find_match` | method | 16347–16386 | 40 | — | `impl WorkspaceWindow` |
| `scrollbar_metrics` | method | 20917–21062 | 146 | — | `impl WorkspaceWindow` |
| `scrollbar_progress_from_units` | fn | 39058–39064 | 7 | — | — |
| `scrollbar_track_progress` | method | 17857–17870 | 14 | — | `impl WorkspaceWindow` |
| `search_accepts_platform_input` | method | 13334–13336 | 3 | — | `impl WorkspaceWindow` |
| `search_as_typed` | method | 14139–14152 | 14 | — | `impl WorkspaceWindow` |
| `search_captures_keyboard` | method | 13338–13347 | 10 | — | `impl WorkspaceWindow` |
| `search_input_adjacent_caret_utf16` | method | 13800–13817 | 18 | — | `impl WorkspaceWindow` |
| `search_input_caret_utf16` | method | 13357–13369 | 13 | — | `impl WorkspaceWindow` |
| `search_input_selected_text` | method | 21864–21872 | 9 | — | `impl WorkspaceWindow` |
| `search_input_utf16_for_point` | method | 13380–13403 | 24 | — | `impl WorkspaceWindow` |
| `search_input_word_utf16` | method | 13448–13455 | 8 | — | `impl WorkspaceWindow` |
| `search_options_changed` | method | 14170–14186 | 17 | — | `impl WorkspaceWindow` |
| `search_query_mutated` | method | 13862–13878 | 17 | — | `impl WorkspaceWindow` |
| `search_result_tooltip_key` | fn | 997–1003 | 7 | — | — |
| `section_content` | method | 4203–5080 | 878 | — | `impl SettingsWindow` |
| `seek_read_aloud_to` | method | 9093–9113 | 21 | — | `impl WorkspaceWindow` |
| `select_all_editor` | method | 21959–21974 | 16 | — | `impl WorkspaceWindow` |
| `select_all_filter` | method | 13795–13798 | 4 | — | `impl WorkspaceWindow` |
| `select_all_find` | method | 16074–16081 | 8 | — | `impl WorkspaceWindow` |
| `select_all_rename` | method | 12512–12519 | 8 | — | `impl WorkspaceWindow` |
| `select_all_search_input` | method | 21898–21904 | 7 | — | `impl WorkspaceWindow` |
| `select_all_vault_switcher` | method | 21856–21862 | 7 | — | `impl WorkspaceWindow` |
| `select_read_aloud_provider` | method | 7658–7678 | 21 | — | `impl WorkspaceWindow` |
| `selected_character_count` | fn | 39411–39424 | 14 | — | — |
| `selected_character_count_is_utf8_safe_and_normalizes_revers…` | fn | 40481–40498 | 18 | — | `tests` |
| `selected_text_range` | method | 34901–34966 | 66 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `selection_highlight_halves` | fn | 1182–1216 | 35 | — | — |
| `set_editor_font_size` | method | 16601–16616 | 16 | — | `impl WorkspaceWindow` |
| `set_find_options` | method | 16117–16130 | 14 | — | `impl WorkspaceWindow` |
| `set_font_family` | method | 3528–3543 | 16 | — | `impl SettingsWindow` |
| `set_font_family` | method | 32071–32086 | 16 | — | `impl WorkspaceWindow` |
| `set_git_change_staged` | method | 18191–18215 | 25 | — | `impl WorkspaceWindow` |
| `set_plugin_enabled` | method | 3364–3434 | 71 | — | `impl SettingsWindow` |
| `set_plugin_secret_from_clipboard` | method | 3238–3278 | 41 | — | `impl SettingsWindow` |
| `set_read_aloud_follow` | method | 7803–7826 | 24 | — | `impl WorkspaceWindow` |
| `set_right_pane_mode` | method | 20571–20585 | 15 | — | `impl WorkspaceWindow` |
| `set_right_pane_visible` | method | 20542–20560 | 19 | — | `impl WorkspaceWindow` |
| `set_search_input_selection` | method | 13371–13378 | 8 | — | `impl WorkspaceWindow` |
| `set_sidebar_sort` | method | 20084–20116 | 33 | — | `impl WorkspaceWindow` |
| `set_sidebar_visible` | method | 20012–20020 | 9 | — | `impl WorkspaceWindow` |
| `set_tab_color` | method | 22211–22231 | 21 | — | `impl WorkspaceWindow` |
| `set_tree_label` | method | 22782–22795 | 14 | — | `impl WorkspaceWindow` |
| `set_vault_switcher_selection` | method | 13180–13187 | 8 | — | `impl WorkspaceWindow` |
| `setting_row` | method | 3773–3806 | 34 | — | `impl SettingsWindow` |
| `settings_button` | method | 32284–32308 | 25 | — | `impl WorkspaceWindow` |
| `settings_font_button` | method | 32100–32140 | 41 | — | `impl WorkspaceWindow` |
| `settings_nav_item` | method | 32310–32338 | 29 | — | `impl WorkspaceWindow` |
| `settings_row` | method | 32340–32372 | 33 | — | `impl WorkspaceWindow` |
| `settle_editor_page_history` | method | 17804–17821 | 18 | — | `impl WorkspaceWindow` |
| `shape_editor_number` | fn | 35498–35522 | 25 | — | — |
| `shape_editor_static_line` | fn | 35479–35496 | 18 | — | — |
| `shaped_single_line_width` | fn | 1622–1645 | 24 | — | — |
| `short_inline_title_name_never_scrolls` | fn | 41660–41663 | 4 | — | `iteration27_rename_tests` |
| `show_file_tree` | method | 20022–20037 | 16 | — | `impl WorkspaceWindow` |
| `show_find_event` | method | 7604–7618 | 15 | — | `impl WorkspaceWindow` |
| `show_flat_files` | method | 20039–20045 | 7 | — | `impl WorkspaceWindow` |
| `show_git_changes` | method | 20073–20082 | 10 | — | `impl WorkspaceWindow` |
| `show_language_mock` | method | 2170–2174 | 5 | — | `impl LandingWindow` |
| `show_notice` | method | 7562–7567 | 6 | — | `impl WorkspaceWindow` |
| `show_read_only_edit_notice` | method | 16722–16738 | 17 | — | `impl WorkspaceWindow` |
| `show_sync_mock` | method | 2164–2168 | 5 | — | `impl LandingWindow` |
| `sidebar_filter_folded` | method | 13525–13535 | 11 | — | `impl WorkspaceWindow` |
| `sidebar_follow_button` | method | 25897–25925 | 29 | — | `impl WorkspaceWindow` |
| `sidebar_resize_owns_cursor` | method | 20492–20502 | 11 | — | `impl WorkspaceWindow` |
| `sidebar_settings_button` | method | 26022–26044 | 23 | — | `impl WorkspaceWindow` |
| `soft_wrap_filename` | fn | 1308–1324 | 17 | — | — |
| `source` | method | 5285–5292 | 8 | — | `impl FileOperationKind` |
| `source_offset_for_pointer` | fn | 38318–38348 | 31 | — | — |
| `source_offset_for_pointer_row` | fn | 38219–38240 | 22 | — | — |
| `spawn_create` | method | 22368–22372 | 5 | — | `impl WorkspaceWindow` |
| `spawn_create_with_parent` | method | 22384–22461 | 78 | — | `impl WorkspaceWindow` |
| `spawn_external_export` | method | 21501–21504 | 4 | — | `impl WorkspaceWindow` |
| `spawn_external_export_target` | method | 21459–21499 | 41 | — | `impl WorkspaceWindow` |
| `spawn_external_reconcile` | method | 23278–23292 | 15 | — | `impl WorkspaceWindow` |
| `spawn_file_operation` | method | 12811–12924 | 114 | — | `impl WorkspaceWindow` |
| `spawn_import_external_paths` | method | 8027–8075 | 49 | — | `impl WorkspaceWindow` |
| `spawn_open_note` | method | 10979–10982 | 4 | — | `impl WorkspaceWindow` |
| `spawn_workspace_switch` | method | 19500–19574 | 75 | — | `impl WorkspaceWindow` |
| `spell_suggestion_request_at` | method | 15307–15347 | 41 | — | `impl WorkspaceWindow` |
| `spellcheck_rebase_drops_ranges_crossed_by_deletion` | fn | 40429–40443 | 15 | — | `tests` |
| `spellcheck_rebase_shifts_unaffected_ranges_and_drops_edited…` | fn | 40400–40427 | 28 | — | `tests` |
| `spelling_block_height` | fn | 38183–38200 | 18 | — | — |
| `split_activity_rail_plugins` | fn | 473–490 | 18 | — | — |
| `spoken_estimate_ignores_the_markup_the_synthesizer_never_se…` | fn | 41589–41600 | 12 | — | `iteration27_rename_tests` |
| `spoken_line_estimate_maps_audio_fraction_onto_the_chunk_cha…` | fn | 41525–41543 | 19 | — | `iteration27_rename_tests` |
| `spoken_row_extent` | method | 5472–5524 | 53 | — | `impl EditorTextLayout` |
| `spotlight_highlight_terms` | fn | 1027–1035 | 9 | — | — |
| `spotlight_title_text` | fn | 1005–1025 | 21 | — | — |
| `stable_block_height` | fn | 39107–39128 | 22 | — | — |
| `stable_block_span` | fn | 39098–39105 | 8 | — | — |
| `stable_fraction_within_block` | fn | 39130–39140 | 11 | — | — |
| `stable_offset_within_block` | fn | 39142–39171 | 30 | — | — |
| `start_initial_index` | fn | 39264–39384 | 121 | — | — |
| `start_next_read_aloud_render` | method | 8942–8951 | 10 | — | `impl WorkspaceWindow` |
| `start_pending_editor_scroll_tween` | method | 17297–17375 | 79 | — | `impl WorkspaceWindow` |
| `start_read_aloud_from_ui` | method | 7791–7801 | 11 | — | `impl WorkspaceWindow` |
| `start_read_aloud_plan` | method | 8349–8366 | 18 | — | `impl WorkspaceWindow` |
| `start_read_aloud_render_job` | method | 8935–8940 | 6 | — | `impl WorkspaceWindow` |
| `start_watcher_service` | fn | 39200–39262 | 63 | — | — |
| `starts_a_wrapped_row` | method | 5432–5453 | 22 | — | `impl EditorTextLayout` |
| `status_bar_inset` | method | 30792–30806 | 15 | — | `impl WorkspaceWindow` |
| `status_read_aloud_button` | method | 30808–30867 | 60 | — | `impl WorkspaceWindow` |
| `status_right_pane_toggle` | method | 25856–25895 | 40 | — | `impl WorkspaceWindow` |
| `status_sidebar_toggle` | method | 26787–26823 | 37 | — | `impl WorkspaceWindow` |
| `std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet…` | use | 142–151 | 10 | — | `std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet, VecDeque}, ops::Range, path::PathBuf, rc::Rc, sync::Arc, thread, time` |
| `step_editor_font_size` | method | 16591–16599 | 9 | — | `impl WorkspaceWindow` |
| `step_git_history_preview` | method | 16740–16768 | 29 | — | `impl WorkspaceWindow` |
| `stop_editor_drag_autoscroll` | method | 11527–11529 | 3 | — | `impl WorkspaceWindow` |
| `stop_read_aloud` | method | 9151–9158 | 8 | — | `impl WorkspaceWindow` |
| `stop_read_aloud_after_document_change` | method | 9239–9242 | 4 | — | `impl WorkspaceWindow` |
| `super::*` | use | 39558–39558 | 1 | — | `tests::super` |
| `super::*` | use | 41330–41330 | 1 | — | `iteration33_table_layout_tests::super` |
| `super::*` | use | 41496–41496 | 1 | — | `iteration27_rename_tests::super` |
| `sync_editor_focus_mode_panels` | method | 28143–28168 | 26 | — | `impl WorkspaceWindow` |
| `sync_editor_list` | method | 28685–28801 | 117 | — | `impl WorkspaceWindow` |
| `sync_editor_top_anchor` | method | 17206–17211 | 6 | — | `impl WorkspaceWindow` |
| `sync_flat_list_rows` | method | 22832–22864 | 33 | — | `impl WorkspaceWindow` |
| `sync_media_session` | method | 8751–8808 | 58 | — | `impl WorkspaceWindow` |
| `sync_outline_list_rows` | method | 25720–25763 | 44 | — | `impl WorkspaceWindow` |
| `sync_reveal_to_active_cursor` | method | 11957–11974 | 18 | — | `impl WorkspaceWindow` |
| `sync_search_results_list` | method | 27031–27046 | 16 | — | `impl WorkspaceWindow` |
| `sync_session_model` | method | 22604–22625 | 22 | — | `impl WorkspaceWindow` |
| `sync_tree_list_rows` | method | 22797–22830 | 34 | — | `impl WorkspaceWindow` |
| `tab_ground` | fn | 1141–1167 | 27 | — | — |
| `tab_label_color_name` | fn | 1169–1180 | 12 | — | — |
| `table_cell_box_widths` | fn | 35626–35658 | 33 | — | — |
| `table_cells_wrap_and_align_on_the_text_instead_of_the_block` | fn | 41432–41456 | 25 | — | `iteration33_table_layout_tests` |
| `table_column_metrics_are_cached_per_table_and_typography` | fn | 41458–41491 | 34 | — | `iteration33_table_layout_tests` |
| `table_column_metrics_px` | fn | 35566–35624 | 59 | — | — |
| `table_row_box_widths_degrade_honestly_when_nothing_fits` | fn | 41410–41430 | 21 | — | `iteration33_table_layout_tests` |
| `table_row_box_widths_fill_the_readable_column_exactly` | fn | 41347–41364 | 18 | — | `iteration33_table_layout_tests` |
| `table_row_box_widths_keep_the_columns_in_proportion` | fn | 41385–41408 | 24 | — | `iteration33_table_layout_tests` |
| `table_row_box_widths_never_squeeze_text_below_min_content` | fn | 41366–41383 | 18 | — | `iteration33_table_layout_tests` |
| `tests` | mod | 39556–41326 | 1771 | — | — |
| `text` | method | 5718–5726 | 9 | — | `impl PendingEditorBlockLayout` |
| `text_for_range` | method | 34849–34899 | 51 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `the_old_line_interpolation_slips_after_the_animation_ends` | fn | 40023–40064 | 42 | — | `tests` |
| `the_visible_source_lines_account_for_wrapping` | fn | 40653–40669 | 17 | — | `tests` |
| `theme_controls` | method | 4046–4201 | 156 | — | `impl SettingsWindow` |
| `theme_mode_button` | method | 3928–3953 | 26 | — | `impl SettingsWindow` |
| `theme_variant_card` | method | 3955–4044 | 90 | — | `impl SettingsWindow` |
| `tick` | method | 7236–7555 | 320 | — | `impl WorkspaceWindow` |
| `tick_editor_drag_autoscroll` | method | 11491–11525 | 35 | — | `impl WorkspaceWindow` |
| `title` | method | 2719–2730 | 12 | — | `impl SettingsSection` |
| `title` | method | 2768–2775 | 8 | — | `impl FontSettingTarget` |
| `toggle_editor_focus_mode` | method | 28170–28208 | 39 | — | `impl WorkspaceWindow` |
| `toggle_editor_width_mode` | method | 16680–16693 | 14 | — | `impl WorkspaceWindow` |
| `toggle_find_bar_width` | method | 16341–16345 | 5 | — | `impl WorkspaceWindow` |
| `toggle_find_replace_row` | method | 15637–15643 | 7 | — | `impl WorkspaceWindow` |
| `toggle_git_history` | method | 18904–18913 | 10 | — | `impl WorkspaceWindow` |
| `toggle_loose_search` | method | 14188–14193 | 6 | — | `impl WorkspaceWindow` |
| `toggle_read_aloud` | method | 8810–8887 | 78 | — | `impl WorkspaceWindow` |
| `toggle_read_aloud_panel` | method | 8084–8088 | 5 | — | `impl WorkspaceWindow` |
| `toggle_read_aloud_recording` | method | 9003–9060 | 58 | — | `impl WorkspaceWindow` |
| `toggle_read_only_mode` | method | 16657–16678 | 22 | — | `impl WorkspaceWindow` |
| `toggle_reading_mode` | method | 16618–16637 | 20 | — | `impl WorkspaceWindow` |
| `toggle_regex_search` | method | 14195–14198 | 4 | — | `impl WorkspaceWindow` |
| `toggle_right_pane` | method | 20538–20540 | 3 | — | `impl WorkspaceWindow` |
| `toggle_search_case` | method | 14200–14203 | 4 | — | `impl WorkspaceWindow` |
| `toggle_search_whole_word` | method | 14205–14208 | 4 | — | `impl WorkspaceWindow` |
| `toggle_show_markdown_source` | method | 16639–16655 | 17 | — | `impl WorkspaceWindow` |
| `toggle_sidebar` | method | 20118–20120 | 3 | — | `impl WorkspaceWindow` |
| `toggle_sidebar_follow_active` | method | 23011–23032 | 22 | — | `impl WorkspaceWindow` |
| `toggle_tab_lock` | method | 22193–22209 | 17 | — | `impl WorkspaceWindow` |
| `toggle_task_checkbox_at` | method | 11297–11328 | 32 | — | `impl WorkspaceWindow` |
| `toggle_tree_folder` | method | 11241–11254 | 14 | — | `impl WorkspaceWindow` |
| `toggle_vault_switcher` | method | 20135–20151 | 17 | — | `impl WorkspaceWindow` |
| `top_of` | method | 39616–39618 | 3 | — | `impl PageSim` |
| `top_vault_selector` | method | 26726–26785 | 60 | — | `impl WorkspaceWindow` |
| `trailing_ellipsis_to_width` | fn | 1681–1726 | 46 | — | — |
| `tree_label_color` | fn | 1119–1129 | 11 | — | — |
| `tree_projection_cache_matches` | fn | 6216–6231 | 16 | — | — |
| `tree_sort_button` | method | 25927–25956 | 30 | — | `impl WorkspaceWindow` |
| `two_page_offsets_are_the_same_only_within_a_sub_pixel` | fn | 39874–39886 | 13 | — | `tests` |
| `typography_generation` | method | 6145–6165 | 21 | — | `impl EditorSurface` |
| `ui_px` | fn | 38893–38900 | 8 | — | — |
| `ui_text_px` | fn | 38888–38891 | 4 | — | — |
| `ui_text_scale` | fn | 38873–38882 | 10 | — | — |
| `uninstall_plugin` | method | 3436–3466 | 31 | — | `impl SettingsWindow` |
| `unix_now_ms` | fn | 1218–1224 | 7 | — | — |
| `unmark_text` | method | 35007–35030 | 24 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `update_activity_rail_drag` | method | 24950–24966 | 17 | — | `impl WorkspaceWindow` |
| `update_editor_drag_autoscroll` | method | 11450–11489 | 40 | — | `impl WorkspaceWindow` |
| `update_filter_drag` | method | 13649–13671 | 23 | — | `impl WorkspaceWindow` |
| `update_find_field_drag` | method | 29271–29295 | 25 | — | `impl WorkspaceWindow` |
| `update_minimap_drag` | method | 17956–18000 | 45 | — | `impl WorkspaceWindow` |
| `update_read_aloud_offset` | method | 7984–7996 | 13 | — | `impl WorkspaceWindow` |
| `update_right_pane_resize` | method | 20603–20617 | 15 | — | `impl WorkspaceWindow` |
| `update_scrollbar_drag` | method | 21286–21315 | 30 | — | `impl WorkspaceWindow` |
| `update_search_input_drag` | method | 13457–13477 | 21 | — | `impl WorkspaceWindow` |
| `update_sidebar_resize` | method | 20504–20516 | 13 | — | `impl WorkspaceWindow` |
| `update_tree_drag` | method | 19842–19858 | 17 | — | `impl WorkspaceWindow` |
| `utc_timestamp_label` | fn | 1326–1340 | 15 | — | — |
| `utf8_offset_for_utf16_in_str` | fn | 38852–38871 | 20 | pub(crate) | — |
| `validate_tts_manifest_exports` | fn | 2800–2853 | 54 | — | — |
| `vault_display_name` | method | 8700–8709 | 10 | — | `impl WorkspaceWindow` |
| `vault_switcher_accepts_platform_input` | method | 13154–13156 | 3 | — | `impl WorkspaceWindow` |
| `vault_switcher_caret_utf16` | method | 13166–13178 | 13 | — | `impl WorkspaceWindow` |
| `vault_switcher_selected_text` | method | 21815–21824 | 10 | — | `impl WorkspaceWindow` |
| `vertical_scrollbar_geometry` | fn | 39182–39198 | 17 | — | — |
| `watcher_echo_is_only_recognized_for_matching_delete_create_…` | fn | 41816–41838 | 23 | — | `iteration27_rename_tests` |
| `watcher_echo_matches_known_rename` | fn | 39523–39535 | 13 | — | — |
| `windows_caption_cluster` | fn | 304–359 | 56 | — | — |
| `with_error` | method | 1944–1963 | 20 | pub | `impl LandingWindow` |
| `word_range_utf16` | fn | 38529–38543 | 15 | pub(crate) | — |
| `word_range_utf16_counts_astral_characters_as_surrogate_pairs` | fn | 41181–41189 | 9 | — | `tests` |
| `word_range_utf16_matches_the_rename_segmenter_in_field_offs…` | fn | 41171–41179 | 9 | — | `tests` |
| `word_range_utf16_stays_inside_the_field_and_on_its_boundari…` | fn | 41191–41206 | 16 | — | `tests` |
| `wrap_aware_visible_units` | fn | 39038–39056 | 19 | — | — |
| `wrapped_row_index` | fn | 5329–5339 | 11 | — | — |
| `zoom_shortcut_targets_editor` | method | 16559–16589 | 31 | — | `impl WorkspaceWindow` |

</details>

<a id="f0-regen"></a>

### How to regenerate

```sh
# from the repository root
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- crates/app/src/ui/window.rs -o docs/working/inkvault-iteration-67-window-rs-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window.rs` -o `crates/app/src/ui/window.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

