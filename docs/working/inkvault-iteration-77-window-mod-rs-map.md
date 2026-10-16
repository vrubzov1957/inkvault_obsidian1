# Rust file map

Generated from the parsed syntax tree, not by reading the file. Every line number
is 1-based and inclusive, and comes from the token spans of the AST. Regenerate with
the command in [How to regenerate](#f0-regen); the map goes stale as the file changes.

```text
tools/rust-file-map/target/debug/rust-file-map crates/app/src/ui/window/mod.rs -o docs/working/inkvault-iteration-77-window-mod-rs-map.md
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
- [File 1 — `crates/app/src/ui/window/mod.rs`](#f0)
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
| `crates/app/src/ui/window/mod.rs` | 23899 | 275 | 816 | 542 | 3 | 6 | `808f8cf` |

<a id="aggregate"></a>

## Aggregate

_One file — see [Summary by kind](#f0-summary) below._

<a id="f0"></a>

## File 1 — `crates/app/src/ui/window/mod.rs`

<a id="f0-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 23899 |
| Bytes | 1101939 (1076.1 KiB) |
| Top-level items | 275 |
| Items (nested included) | 816 |
| Functions & methods | 542 |
| Free functions | 1 — 1 top-level, 0 declared inside a body |
| Impl blocks | 12 |
| Trait impls | 5 |
| Types | 62 |
| Traits | 0 |
| Tests | 0 in 3 test module(s) |
| Doc coverage | 244 / 786 (31.0%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 3 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 1 |
| Parsed from commit | `808f8cf` |
| Working tree | clean |
| Largest item | `impl WorkspaceWindow` — 19746 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `impl WorkspaceWindow` | impl | 2479–22224 | 19746 | 82.6% | 494 items |
| `impl Render for EditorSurface` | trait impl | 22786–23559 | 774 | 3.2% | 1 items |
| `impl EntityInputHandler for WorkspaceWindow` | trait impl | 22257–22772 | 516 | 2.2% | 8 items |
| `WorkspaceWindow` | struct | 1988–2447 | 460 | 1.9% | 201 members |
| `impl Render for WorkspaceWindow` | trait impl | 23561–23818 | 258 | 1.1% | 1 items |
| `impl EditorTextLayout` | impl | 1027–1283 | 257 | 1.1% | 9 items |
| `impl EditorSurface` | impl | 1756–1848 | 93 | 0.4% | 4 items |
| `impl EditorPreparedBlockCache` | impl | 1523–1593 | 71 | 0.3% | 4 items |
| `impl EditorShapedLineCache` | impl | 1595–1662 | 68 | 0.3% | 4 items |
| `impl EditorNumberShapeCache` | impl | 1664–1731 | 68 | 0.3% | 4 items |
| `impl SettingsSection` | impl | 786–828 | 43 | 0.2% | 3 items |
| `EditorScrollRequest` | struct | 1889–1923 | 35 | 0.1% | 5 members |

<a id="f0-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 1 | 15 | 0.1% |
| method | 541 | 21447 | 89.7% |
| struct | 47 | 877 | 3.7% |
| enum | 15 | 148 | 0.6% |
| type alias | 3 | 17 | 0.1% |
| impl | 12 | 20424 | 85.5% |
| trait impl | 5 | 1583 | 6.6% |
| const | 130 | 443 | 1.9% |
| mod | 32 | 35 | 0.1% |
| use | 30 | 176 | 0.7% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 542 — `&self` 159, `&mut self` 372, `self` 3, no receiver 8, `async` 0
- **Visibility**: 4 `pub`, 2 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 810 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 244 / 786 (31.0%) of documentable items

<a id="f0-lines"></a>

### Line-range map (top level)

Everything in file order. `Len` includes the item's own attributes and doc comments.
`→` points at the matching table below.

```text
     1–3            3  use           —            crate::platform::media_session::{MediaSession, MediaSessionEven… 
     4–80          77  use           —            crate::{app_events::AppEvent, bootstrap::{self, WorkspaceInit},… 
    81–81           1  use           —            async_channel::{Receiver, Sender}                                
    82–91          10  use           —            gpui::{AnyElement, AnyWindowHandle, App, AppContext, BorderStyl… 
    92–138         47  use           —            inkvault_core::{DocumentId, FileId, Revision, SourceOffset, Utf… 
   139–143          5  use           —            inkvault_search_index::{IndexCommand, IndexDocument, IndexExpec… 
   144–153         10  use           —            std::{cell::{Cell, RefCell}, collections::{BTreeSet, HashMap, H… 
   155–155          1  const         —            EVENT_PUMP                                                       
   156–156          1  const         —            AUTOSAVE_DELAY                                                   
   157–157          1  const         —            SEARCH_DELAY                                                     
   158–158          1  const         —            SPOTLIGHT_CONTENT_DELAY                                          
   159–159          1  const         —            CARET_BLINK                                                      
   164–164          1  const         —            CARET_REVEAL_PRECISE_FRAMES                                      
   165–165          1  const         —            CARET_ENTER_SCROLL_FRAMES                                        
   166–166          1  const         —            CARET_ENTER_SCROLL_FRAME                                         
   167–167          1  const         —            SESSION_WRITE_DELAY                                              
   168–168          1  const         —            LIVE_VIEW_STATE_CAPTURE_INTERVAL                                 
   169–169          1  const         —            SIDEBAR_VIEW_STATE_CAPTURE_INTERVAL                              
   170–170          1  const         —            INDEX_HEALTH_RECHECK_DELAY                                       
   176–176          1  const         —            EXTERNAL_EXISTENCE_POLL_INTERVAL                                 
   181–181          1  const         —            EXTERNAL_EXISTENCE_ACTIVATION_FLOOR                              
   182–182          1  const         —            SCROLLBAR_INSET                                                  
   183–183          1  const         —            SCROLLBAR_WIDTH                                                  
   184–184          1  const         —            SCROLLBAR_MIN_THUMB                                              
   191–191          1  const         —            SIDEBAR_RESIZE_GRAB_WIDTH                                        
   192–192          1  const         —            SIDEBAR_RESIZE_GRAB_OUTSIDE                                      
   193–193          1  const         —            SIDEBAR_RESIZE_GRAB_GROUP                                        
   195–206         12  const         —            SIDEBAR_FILTER_HEIGHT                                            
   208–213          6  const         —            GIT_CHANGE_ROW_HEIGHT                                            
   214–214          1  const         —            SIDEBAR_FILTER_INPUT_HEIGHT                                      
   215–221          7  const         —            SIDEBAR_FILTER_CLEAR_SIZE                                        
   222–222          1  const         —            SIDEBAR_FILTER_CLEAR_INSET                                       
   223–224          2  const         —            SIDEBAR_FILTER_CLEAR_RESERVE                                     
   226–233          8  const         —            FLAT_ROW_PREVIEW_MAX_CHARS                                       
   235–240          6  const         —            FLAT_PREVIEW_WINDOW_BACK                                         
   242–247          6  const         —            FLAT_PREVIEW_WINDOW_AHEAD                                        
   249–254          6  const         —            FLAT_PREVIEW_CACHE_MAX                                           
   256–257          2  const         —            FLAT_TWO_LINE_LINE_HEIGHT                                        
   259–261          3  const         —            FLAT_TWO_LINE_PREVIEW_SCALE                                      
   263–263          1  const         —            INLINE_TITLE_FONT_SCALE                                          
   264–264          1  const         —            INLINE_TITLE_ROW_HEIGHT                                          
   265–267          3  const         —            INLINE_TITLE_BOTTOM_PADDING                                      
   268–268          1  const         —            TREE_DRAG_THRESHOLD_PX                                           
   269–269          1  const         —            ACTIVITY_RAIL_DRAG_THRESHOLD_PX                                  
   270–275          6  const         —            TAB_DRAG_THRESHOLD_PX                                            
   276–282          7  const         —            ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER                               
   283–283          1  const         —            EDITOR_TOOLBAR_HORIZONTAL_PADDING                                
   284–291          8  const         —            TOPBAR_CONTROL_WIDTH                                             
   292–292          1  const         —            TOPBAR_CONTROL_HEIGHT                                            
   293–293          1  const         —            TOPBAR_ICON_SIZE                                                 
   294–294          1  const         —            EDITOR_TOOLBAR_CONTROL_GAP                                       
   295–302          8  const         —            NORMAL_TOPBAR_HEIGHT                                             
   303–310          8  const         —            WINDOWS_CAPTION_BUTTON_WIDTH                                     
   311–317          7  const         —            WINDOWS_FLOATING_CAPTION_HEIGHT                                  
   319–319          1  mod           —            caption                                                          
   320–320          1  use           —            caption::*                                                       
   322–322          1  const         —            TABBAR_HEIGHT                                                    
   324–329          6  const         —            STATUS_BAR_HEIGHT                                                
   331–336          6  const         —            RAIL_BUTTON_SIZE                                                 
   337–337          1  const         —            RAIL_ICON_SIZE                                                   
   338–338          1  const         —            RAIL_ITEM_GAP                                                    
   339–339          1  const         —            RAIL_HORIZONTAL_PADDING                                          
   341–346          6  const         —            RAIL_SECTION_DIVIDER_WIDTH                                       
   347–347          1  const         —            RAIL_SECTION_DIVIDER_HEIGHT                                      
   348–348          1  const         —            RAIL_SECTION_DIVIDER_ALPHA                                       
   350–363         14  const         —            MAX_ACTIVITY_RAIL_PLUGIN_MODES                                   
   364–364          1  const         —            ACTIVITY_RAIL_INLINE_PLUGIN_MODES                                
   366–371          6  const         —            ACTIVITY_RAIL_OVERFLOW_COLUMNS                                   
   373–378          6  type alias    —            ActivityRailPluginEntry                                          
   380–380          1  mod           —            chrome_helpers                                                   
   381–381          1  use           —            chrome_helpers::*                                                
   383–388          6  const         —            TOP_CHROME_COLLAPSED_WIDTH                                       
   390–396          7  const         —            SEARCH_MIN_INDEXED_QUERY_CHARS                                   
   397–397          1  const         —            GIT_HISTORY_POPUP_GAP                                            
   398–398          1  const         —            EDITOR_SCROLL_FALLBACK_ROW_HEIGHT                                
   403–403          1  const         —            EDITOR_DRAG_AUTOSCROLL_BAND                                      
   404–404          1  const         —            EDITOR_DRAG_AUTOSCROLL_MAX_STEP                                  
   405–405          1  const         —            EDITOR_DRAG_AUTOSCROLL_TICK                                      
   409–409          1  const         —            EDITOR_LIST_OVERDRAW_PX                                          
   413–413          1  const         —            EDITOR_PREPARED_BLOCK_CACHE_LIMIT                                
   414–414          1  const         —            EDITOR_SHAPED_LINE_CACHE_LIMIT                                   
   415–415          1  const         —            EDITOR_NUMBER_SHAPE_CACHE_LIMIT                                  
   416–418          3  const         —            EDITOR_TABLE_METRICS_CACHE_LIMIT                                 
   419–420          2  const         —            TABLE_CELL_PADDING_X                                             
   421–422          2  const         —            TABLE_CELL_RULE_WIDTH                                            
   423–424          2  const         —            TABLE_ROW_EDGE_WIDTH                                             
   425–425          1  const         —            TRANSFORM_PREVIEW_OVERDRAW_PX                                    
   426–426          1  const         —            GIT_STATUS_DELAY                                                 
   427–427          1  const         —            GIT_CHANGES_REFRESH_INTERVAL                                     
   428–428          1  const         —            GIT_HISTORY_LIMIT                                                
   429–429          1  const         —            MINIMAP_UPDATE_DELAY                                             
   430–430          1  const         —            MINIMAP_RETRY_DELAY                                              
   431–431          1  const         —            MINIMAP_AUTO_LINE_THRESHOLD                                      
   432–432          1  const         —            MINIMAP_WHEEL_LINE_PX                                            
   433–433          1  const         —            MINIMAP_WHEEL_SCROLL_MULTIPLIER                                  
   434–434          1  const         —            MINIMAP_DRAG_THRESHOLD_PX                                        
   435–435          1  const         —            SCROLL_TO_TOP_FRAMES                                             
   436–436          1  const         —            SCROLL_TO_TOP_FRAME                                              
   437–446         10  const         —            EDITOR_SCROLL_TWEEN_FRAMES                                       
   447–447          1  const         —            EDITOR_SCROLL_TWEEN_FRAME                                        
   448–462         15  const         —            PAGE_SCROLL_OVERLAP_LINES                                        
   463–465          3  const         —            PAGE_SCROLL_HISTORY_LIMIT                                        
   466–466          1  const         —            BASE_REM_SIZE                                                    
   467–467          1  const         —            UI_ZOOM_STEP                                                     
   468–469          2  const         —            EDITOR_FONT_SIZE_STEP                                            
   470–472          3  const         —            EDITOR_FONT_SIZE_MIN                                             
   473–473          1  const         —            EDITOR_FONT_SIZE_MAX                                             
   474–476          3  const         —            FIND_FIELD_FONT_BASE                                             
   478–484          7  const         —            FIND_BAR_STANDARD_WIDTH                                          
   485–489          5  const         —            FIND_BAR_MIN_WIDTH                                               
   490–491          2  const         —            FIND_BAR_EDGE_INSET                                              
   492–499          8  const         —            FIND_BAR_WIDEN_STRIP_WIDTH                                       
   500–504          5  const         —            FIND_BAR_CONTROL_SIZE                                            
   505–506          2  const         —            FIND_BAR_OPTION_SIZE                                             
   507–513          7  const         —            FIND_BAR_OPTIONS_WIDTH                                           
   514–515          2  const         —            FIND_BAR_GAP                                                     
   516–518          3  const         —            FIND_BAR_OPTION_GAP                                              
   519–523          5  const         —            FIND_BAR_ACTION_WIDTH                                            
   524–525          2  const         —            FIND_BAR_FIELD_COLUMN                                            
   526–548         23  const         —            FIND_BAR_COLUMNS                                                 
   550–555          6  const         —            FIND_BAR_ALL_WIDTH                                               
   557–562          6  const         —            _                                                                
   564–565          2  const         —            FIND_EVENT_TTL                                                   
   567–572          6  const         —            FIND_EVENT_FADE                                                  
   574–579          6  const         —            FIND_COUNT_ALPHA                                                 
   580–580          1  const         —            FIND_COUNT_EMPTY_ALPHA                                           
   581–581          1  const         —            FIND_EVENT_ALPHA                                                 
   583–590          8  const         —            FIND_REGEX_METACHARACTERS                                        
   592–597          6  const         —            FIND_END_OF_MATCHES_NOTICE                                       
   598–598          1  const         —            FIND_START_OF_MATCHES_NOTICE                                     
   599–605          7  const         —            FIND_COUNT_PENDING_LABEL                                         
   606–608          3  const         —            FIND_NO_MORE_BELOW                                               
   609–609          1  const         —            FIND_NO_MORE_ABOVE                                               
   611–615          5  const         —            FIND_MATCH_OUTLINE_WIDTH                                         
   616–621          6  const         —            FIND_MATCH_CORNER_RADIUS                                         
   623–628          6  const         —            TOOLTIP_PREVIEW_LINE_CHARS                                       
   630–630          1  mod           —            search_helpers                                                   
   631–631          1  use           —            search_helpers::*                                                
   633–633          1  mod           —            editor_page_math                                                 
   634–634          1  use           —            editor_page_math::*                                              
   636–642          7  const         —            SPINNER_GLYPH_STEP                                               
   644–652          9  const         —            TREE_LABEL_OPTIONS                                               
   654–666         13  const         —            TAB_LABEL_TINT_ALPHA                                             
   667–667          1  const         —            TAB_LABEL_TINT_ALPHA_ACTIVE                                      
   669–669          1  mod           —            fmt                                                              
   670–670          1  use           —            fmt::*                                                           
   672–672          1  mod           —            external_flat                                                    
   673–673          1  use           —            external_flat::*                                                 
   675–687         13  struct        —            FlatPreviewEntry                                                 
   689–689          1  mod           —            text_measure                                                     
   690–690          1  use           —            text_measure::*                                                  
   692–692          1  mod           —            landing                                                          
   693–693          1  use           pub          landing::LandingWindow                                           
   695–700          6  enum          —            RenameSurface                                                    
   702–713         12  struct        —            RenameEdit                                                       
   715–720          6  struct        —            ExpectedSelfRename                                               
   722–741         20  struct        —            PendingRenamePreview                                             
   743–754         12  struct        —            PendingGitRenameDecision                                         
   756–762          7  struct        —            GitRenameInFlight                                                
   764–764          1  mod           —            overlays                                                         
   765–765          1  use           —            overlays::*                                                      
   767–771          5  enum          —            NavigationDisposition                                            
   773–784         12  enum          —            SettingsSection                                                  
   786–828         43  impl          —            impl SettingsSection                                             → [impl](#f0-at-786)
   830–836          7  enum          —            FontSettingTarget                                                
   838–847         10  impl          —            impl FontSettingTarget                                           → [impl](#f0-at-838)
   849–849          1  mod           —            settings                                                         
   850–850          1  use           pub          settings::SettingsWindow                                         
   852–866         15  fn            —            plugin_manifest_color                                            
   868–880         13  enum          —            ScrollbarKind                                                    
   882–886          5  struct        —            ScrollbarDrag                                                    
   888–895          8  struct        —            MinimapPointerGesture                                            
   897–901          5  enum          —            SidebarFileView                                                  
   903–908          6  enum          —            SidebarPanelMode                                                 
   910–916          7  struct        —            TreeDragState                                                    
   918–922          5  enum          —            ActivityRailSection                                              
   924–928          5  struct        —            ActivityRailItem                                                 
   930–935          6  struct        —            ActivityRailDragState                                            
   937–951         15  struct        —            TabDragState                                                     
   953–960          8  type alias    —            SidebarFilterState                                               
   962–980         19  enum          —            FileOperationKind                                                
   982–1000        19  impl          —            impl FileOperationKind                                           → [impl](#f0-at-982)
  1002–1006         5  struct        —            PendingFileOperation                                             
  1008–1012         5  struct        —            PendingVaultSwitch                                               
  1014–1019         6  struct        —            EditorShapedLineLayout                                           
  1021–1025         5  enum          —            EditorTextLayout                                                 
  1027–1283       257  impl          —            impl EditorTextLayout                                            → [impl](#f0-at-1027)
  1285–1296        12  struct        —            EditorBlockLayout                                                
  1298–1302         5  impl          —            impl EditorBlockLayout                                           → [impl](#f0-at-1298)
  1304–1304         1  mod           —            editor_shaping                                                   
  1305–1305         1  use           —            editor_shaping::*                                                
  1307–1322        16  struct        —            EditorPointerRowLayout                                           
  1324–1331         8  struct        —            EditorPointerCellLayout                                          
  1333–1344        12  struct        —            EditorDragAutoscroll                                             
  1346–1358        13  struct        —            PendingEditorBlockLayout                                         
  1360–1370        11  impl          —            impl PendingEditorBlockLayout                                    → [impl](#f0-at-1360)
  1372–1378         7  struct        —            PendingTransformPreview                                          
  1380–1384         5  struct        —            PluginCommandChoice                                              
  1386–1396        11  struct        —            PluginCommandPicker                                              
  1398–1404         7  struct        —            EditorFontMetricsCache                                           
  1406–1413         8  struct        —            EditorPreparedBlockKey                                           
  1415–1418         4  struct        —            EditorPreparedBlockCacheEntry                                    
  1420–1425         6  struct        —            EditorPreparedBlockCache                                         
  1427–1431         5  struct        —            EditorShapedLineKey                                              
  1433–1436         4  struct        —            EditorShapedLineCacheEntry                                       
  1438–1443         6  struct        —            EditorShapedLineCache                                            
  1445–1450         6  struct        —            EditorNumberShapeKey                                             
  1452–1455         4  struct        —            EditorNumberShapeCacheEntry                                      
  1457–1462         6  struct        —            EditorNumberShapeCache                                           
  1464–1469         6  struct        —            EditorTableMetrics                                               
  1471–1475         5  struct        —            EditorTableMetricsEntry                                          
  1477–1487        11  struct        —            EditorTableMetricsCache                                          
  1489–1521        33  impl          —            impl EditorTableMetricsCache                                     → [impl](#f0-at-1489)
  1523–1593        71  impl          —            impl EditorPreparedBlockCache                                    → [impl](#f0-at-1523)
  1595–1662        68  impl          —            impl EditorShapedLineCache                                       → [impl](#f0-at-1595)
  1664–1731        68  impl          —            impl EditorNumberShapeCache                                      → [impl](#f0-at-1664)
  1733–1740         8  struct        —            EditorTypographySignature                                        
  1742–1754        13  struct        —            EditorSurface                                                    
  1756–1848        93  impl          —            impl EditorSurface                                               → [impl](#f0-at-1756)
  1850–1857         8  struct        —            TreeProjectionCache                                              
  1859–1864         6  struct        —            QueuedTtsRender                                                  
  1866–1870         5  struct        —            PendingTtsConsent                                                
  1872–1879         8  enum          —            PendingTtsAction                                                 
  1881–1887         7  struct        —            PendingReadAloudDocumentChange                                   
  1889–1923        35  struct        —            EditorScrollRequest                                              
  1925–1942        18  enum          —            EditorPageTurn                                                   
  1944–1955        12  struct        —            CodeCopyConfirmation                                             
  1957–1958         2  const         —            CODE_COPY_CONFIRMATION_TTL                                       
  1960–1965         6  const         —            CODE_COPY_CONTROL_MIN_WIDTH                                      
  1967–1982        16  struct        —            ReplaceUndoReveal                                                
  1984–1986         3  type alias    —            CachedExclusions                                                 
  1988–2447       460  struct        pub          WorkspaceWindow                                                  
  2449–2458        10  enum          —            LinkDestination                                                  
  2460–2460         1  mod           —            plugins                                                          
  2462–2462         1  mod           —            git                                                              
  2464–2464         1  mod           —            read_aloud                                                       
  2466–2466         1  mod           —            spellcheck                                                       
  2470–2470         1  mod           —            spelling                                                         
  2472–2472         1  mod           —            find                                                             
  2476–2476         1  mod           —            shell_policy                                                     
  2477–2477         1  use           —            shell_policy::ShellNoticeDeduper                                 
  2479–22224    19746  impl          —            impl WorkspaceWindow                                             → [impl](#f0-at-2479)
 22226–22255       30  trait impl    —            impl Drop for WorkspaceWindow                                    → [impl](#f0-at-22226)
 22257–22772      516  trait impl    —            impl EntityInputHandler for WorkspaceWindow                      → [impl](#f0-at-22257)
 22774–22778        5  trait impl    —            impl Focusable for WorkspaceWindow                               → [impl](#f0-at-22774)
 22780–22780        1  mod           —            table_layout                                                     
 22781–22781        1  use           —            table_layout::*                                                  
 22783–22783        1  mod           —            editor_render                                                    
 22784–22784        1  use           —            editor_render::*                                                 
 22786–23559      774  trait impl    —            impl Render for EditorSurface                                    → [impl](#f0-at-22786)
 23561–23818      258  trait impl    —            impl Render for WorkspaceWindow                                  → [impl](#f0-at-23561)
 23820–23820        1  mod           —            find_helpers                                                     
 23821–23821        1  use           —            find_helpers::*                                                  
 23823–23823        1  mod           —            editor_pointer                                                   
 23824–23824        1  use           —            editor_pointer::*                                                
 23826–23826        1  mod           pub(crate)   text_utf16                                                       
 23827–23827        1  use           —            text_utf16::*                                                    
 23829–23829        1  mod           —            rename_helpers                                                   
 23830–23830        1  use           —            rename_helpers::*                                                
 23832–23837        6  enum          —            RenameWordClass                                                  
 23839–23839        1  mod           —            editor_scroll                                                    
 23840–23840        1  use           —            editor_scroll::*                                                 
 23842–23842        1  mod           —            ui_scale                                                         
 23843–23843        1  use           —            ui_scale::*                                                      
 23845–23845        1  mod           —            read_aloud_helpers                                               
 23846–23846        1  use           —            read_aloud_helpers::*                                            
 23848–23860       13  struct        —            EditorScrollbarFrameUnits                                        
 23862–23884       23  enum          —            EditorPositionAuthority                                          
 23886–23886        1  mod           —            lifecycle_helpers                                                
 23887–23887        1  use           —            lifecycle_helpers::*                                             
 23889–23889        1  mod           —            vault_paths                                                      
 23890–23890        1  use           —            vault_paths::*                                                   
 23892–23893        2  mod           —            tests                                                            → [tests](#f0-tests)
 23895–23896        2  mod           —            iteration33_table_layout_tests                                   → [tests](#f0-tests)
 23898–23899        2  mod           —            iteration27_rename_tests                                         → [tests](#f0-tests)
```

<a id="f0-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl SettingsSection`](#f0-at-786) | impl | 786–828 | 43 | 0.2% | 3 | 3 |
| [`impl FontSettingTarget`](#f0-at-838) | impl | 838–847 | 10 | 0.0% | 1 | 1 |
| [`impl FileOperationKind`](#f0-at-982) | impl | 982–1000 | 19 | 0.1% | 2 | 2 |
| [`impl EditorTextLayout`](#f0-at-1027) | impl | 1027–1283 | 257 | 1.1% | 9 | 9 |
| [`impl EditorBlockLayout`](#f0-at-1298) | impl | 1298–1302 | 5 | 0.0% | 1 | 1 |
| [`impl PendingEditorBlockLayout`](#f0-at-1360) | impl | 1360–1370 | 11 | 0.0% | 1 | 1 |
| [`impl EditorTableMetricsCache`](#f0-at-1489) | impl | 1489–1521 | 33 | 0.1% | 2 | 2 |
| [`impl EditorPreparedBlockCache`](#f0-at-1523) | impl | 1523–1593 | 71 | 0.3% | 4 | 4 |
| [`impl EditorShapedLineCache`](#f0-at-1595) | impl | 1595–1662 | 68 | 0.3% | 4 | 4 |
| [`impl EditorNumberShapeCache`](#f0-at-1664) | impl | 1664–1731 | 68 | 0.3% | 4 | 4 |
| [`impl EditorSurface`](#f0-at-1756) | impl | 1756–1848 | 93 | 0.4% | 4 | 4 |
| [`impl WorkspaceWindow`](#f0-at-2479) | impl | 2479–22224 | 19746 | 82.6% | 494 | 494 |
| [`impl Drop for WorkspaceWindow`](#f0-at-22226) | trait impl | 22226–22255 | 30 | 0.1% | 1 | 1 |
| [`impl EntityInputHandler for WorkspaceWindow`](#f0-at-22257) | trait impl | 22257–22772 | 516 | 2.2% | 8 | 8 |
| [`impl Focusable for WorkspaceWindow`](#f0-at-22774) | trait impl | 22774–22778 | 5 | 0.0% | 1 | 1 |
| [`impl Render for EditorSurface`](#f0-at-22786) | trait impl | 22786–23559 | 774 | 3.2% | 1 | 1 |
| [`impl Render for WorkspaceWindow`](#f0-at-23561) | trait impl | 23561–23818 | 258 | 1.1% | 1 | 1 |

<a id="f0-at-786"></a>

#### `impl SettingsSection` — lines 786–828 · 43 lines · 3 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 787–799 | 13 | — | self | 9 | 1 | `title` | — |
| 801–813 | 13 | — | self | 9 | 1 | `preference` | — |
| 815–827 | 13 | — | — | 9 | 1 | `from_preference` | — |

<a id="f0-at-838"></a>

#### `impl FontSettingTarget` — lines 838–847 · 10 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 839–846 | 8 | — | self | 4 | 1 | `title` | — |

<a id="f0-at-982"></a>

#### `impl FileOperationKind` — lines 982–1000 · 19 lines · 2 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 983–990 | 8 | — | &self | 1 | 1 | `source` | — |
| 992–999 | 8 | — | &self | 4 | 1 | `progress_message` | — |

<a id="f0-at-1027"></a>

#### `impl EditorTextLayout` — lines 1027–1283 · 257 lines · 9 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1028–1033 | 6 | — | &self | 2 | 1 | `len` | — |
| 1035–1040 | 6 | — | &self | 2 | 1 | `line_height` | — |
| 1042–1049 | 8 | — | &self | 2 | 3 | `bounds` | — |
| 1051–1063 | 13 | — | &self | 2 | 2 | `position_for_index` | — |
| 1065–1086 | 22 | — | &self | 0 | 5 | `starts_a_wrapped_row` | Whether `index` sits exactly on a soft-wrap boundary — that is, whether it is the first byte |
| 1088–1103 | 16 | — | &self | 1 | 1 | `caret_position_for_index` | Caret affinity differs from selection geometry at an exact soft-wrap boundary: GPUI's |
| 1105–1157 | 53 | — | &self | 1 | 3 | `spoken_row_extent` | The **visual row** that `index` starts on, as `(top, width)` in window coordinates: where |
| 1159–1260 | 102 | — | &self | 4 | 4 | `range_row_rects` | The rectangles a byte range covers, one per visual row it spans, in window coordinates. |
| 1262–1282 | 21 | — | &self | 4 | 3 | `index_for_position` | — |

<a id="f0-at-1298"></a>

#### `impl EditorBlockLayout` — lines 1298–1302 · 5 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1299–1301 | 3 | — | &self | 0 | 0 | `block` | — |

<a id="f0-at-1360"></a>

#### `impl PendingEditorBlockLayout` — lines 1360–1370 · 11 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1361–1369 | 9 | — | — | 0 | 0 | `text` | A row that is one run of text: one layout, no cells. Every row except a rendered Markdown |

<a id="f0-at-1489"></a>

#### `impl EditorTableMetricsCache` — lines 1489–1521 · 33 lines · 2 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1490–1502 | 13 | — | &self | 0 | 2 | `get` | — |
| 1504–1520 | 17 | — | &mut self | 1 | 1 | `insert` | — |

<a id="f0-at-1523"></a>

#### `impl EditorPreparedBlockCache` — lines 1523–1593 · 71 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1524–1527 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 1529–1567 | 39 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 1569–1575 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 1577–1592 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f0-at-1595"></a>

#### `impl EditorShapedLineCache` — lines 1595–1662 · 68 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1596–1599 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 1601–1636 | 36 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 1638–1644 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 1646–1661 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f0-at-1664"></a>

#### `impl EditorNumberShapeCache` — lines 1664–1731 · 68 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1665–1668 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 1670–1705 | 36 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 1707–1713 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 1715–1730 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f0-at-1756"></a>

#### `impl EditorSurface` — lines 1756–1848 · 93 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1757–1774 | 18 | — | — | 0 | 1 | `new` | — |
| 1776–1786 | 11 | — | &mut self | 1 | 2 | `projection_generation` | — |
| 1788–1808 | 21 | — | &mut self | 1 | 1 | `typography_generation` | — |
| 1810–1847 | 38 | — | &mut self | 2 | 2 | `editor_text_metrics` | — |

<a id="f0-at-2479"></a>

#### `impl WorkspaceWindow` — lines 2479–22224 · 19746 lines · 494 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2480–2927 | 448 | pub | — | 16 | 7 | `new` | 1 await |
| 2929–3247 | 319 | — | &mut self | 43 | 4 | `tick` | — |
| 3249–3252 | 4 | — | &mut self | 0 | 0 | `reset_caret_blink` | — |
| 3254–3259 | 6 | — | &mut self | 0 | 0 | `show_notice` | — |
| 3261–3294 | 34 | — | &mut self | 1 | 6 | `confirm_code_copy` | 1 await · Put `COPIED` on the code block that was just copied, and take it off again on its own. |
| 3296–3323 | 28 | — | &mut self | 2 | 6 | `drain_open_requests` | Route file-open requests delivered by the operating system. |
| 3325–3373 | 49 | — | &mut self | 5 | 4 | `spawn_import_external_paths` | Import external paths into the live managed workspace without taking a second vault lock. |
| 3375–3381 | 7 | — | &self | 0 | 1 | `file_id_for_document` | The file a document belongs to, for navigation back to the spoken note. |
| 3383–3414 | 32 | — | &mut self | 1 | 1 | `reveal_spoken_document` | Put the reader in front of the note Read Aloud is speaking. |
| 3416–3425 | 10 | — | &self | 0 | 1 | `vault_display_name` | The vault's folder name, for the media session's album line. |
| 3427–3465 | 39 | — | &mut self | 9 | 4 | `drain_media_session_events` | Apply the transport commands the OS media session delivered since the last frame. |
| 3467–3524 | 58 | — | &self | 4 | 3 | `sync_media_session` | Mirror the read-aloud state into the OS media session. |
| 3526–3534 | 9 | — | &self | 0 | 0 | `active_document_file_name` | Full file name -- extension included -- of the document a plugin transform would run against. |
| 3536–3994 | 459 | — | &mut self | 58 | 7 | `apply_event` | — |
| 3996–4068 | 73 | — | &mut self | 8 | 3 | `apply_reconciled_vault` | — |
| 4070–4086 | 17 | — | &self | 1 | 3 | `request_external_observation` | — |
| 4088–4111 | 24 | — | &self | 0 | 1 | `revalidate_active_document_on_activation` | Re-check the open document against disk when this window regains focus. |
| 4113–4161 | 49 | — | &mut self | 4 | 3 | `reload_document_preserving_view` | — |
| 4163–4197 | 35 | — | &self | 9 | 3 | `revalidate_loaded_documents_from_hints` | — |
| 4199–4292 | 94 | — | &mut self | 13 | 7 | `handle_external_deltas` | — |
| 4294–4505 | 212 | — | &mut self | 33 | 8 | `reindex_vault_deltas` | — |
| 4507–4544 | 38 | — | &self | 2 | 4 | `expected_search_index_files` | — |
| 4546–4774 | 229 | — | &mut self | 20 | 8 | `maybe_reconcile_index_health` | — |
| 4776–4811 | 36 | — | &mut self | 2 | 5 | `ensure_note_loaded` | — |
| 4813–4863 | 51 | — | &mut self | 6 | 2 | `navigate_to_file` | — |
| 4865–4868 | 4 | — | &mut self | 0 | 0 | `spawn_open_note` | — |
| 4870–4882 | 13 | — | &mut self | 0 | 0 | `open_empty_tab` | — |
| 4884–4915 | 32 | — | &mut self | 4 | 2 | `activate_tab_flow` | — |
| 4917–4955 | 39 | — | &mut self | 4 | 2 | `navigate_history` | — |
| 4957–4988 | 32 | — | &mut self | 3 | 2 | `capture_active_view_state` | — |
| 4990–5043 | 54 | — | &mut self | 5 | 1 | `capture_live_view_state_if_changed` | — |
| 5045–5093 | 49 | — | &mut self | 1 | 2 | `restore_active_view_state` | — |
| 5095–5125 | 31 | — | &mut self | 5 | 2 | `on_tree_click` | — |
| 5127–5140 | 14 | — | &mut self | 2 | 1 | `toggle_tree_folder` | — |
| 5142–5157 | 16 | — | &mut self | 3 | 2 | `on_tree_double_click` | — |
| 5159–5190 | 32 | — | &mut self | 3 | 3 | `toggle_task_checkbox_at` | — |
| 5192–5231 | 40 | — | &mut self | 6 | 5 | `begin_editor_selection` | — |
| 5233–5270 | 38 | — | &mut self | 6 | 3 | `begin_editor_click_selection` | — |
| 5272–5294 | 23 | — | &mut self | 3 | 1 | `extend_editor_selection` | — |
| 5296–5299 | 4 | — | &mut self | 0 | 0 | `end_editor_selection` | — |
| 5301–5310 | 10 | — | &self | 0 | 0 | `editor_drag_autoscroll_velocity` | Signed pixels per autoscroll tick for a pointer at `pointer_y`, or `None` while the pointer |
| 5312–5351 | 40 | — | &mut self | 3 | 5 | `update_editor_drag_autoscroll` | 1 await · Start, retarget or stop the edge-autoscroll that belongs to the current drag-selection. |
| 5353–5387 | 35 | — | &mut self | 3 | 1 | `tick_editor_drag_autoscroll` | One autoscroll tick. Returns whether the task should keep running. |
| 5389–5391 | 3 | — | &mut self | 0 | 0 | `stop_editor_drag_autoscroll` | — |
| 5393–5412 | 20 | — | &mut self | 0 | 2 | `extend_editor_selection_to_pointer` | Extend the drag-selection to the row under `pointer`, falling back to the closest painted row |
| 5414–5752 | 339 | — | &mut self | 53 | 5 | `on_key_down` | — |
| 5754–5773 | 20 | — | &self | 0 | 0 | `editor_accepts_platform_input` | — |
| 5775–5782 | 8 | — | &mut self | 1 | 1 | `finish_ime_composition` | — |
| 5784–5812 | 29 | — | &mut self | 0 | 0 | `platform_edit_applied` | — |
| 5814–5831 | 18 | — | &mut self | 1 | 1 | `capture_edit_scroll_anchor` | Remember the content the viewport's top edge is over, so the next frame can put it back. |
| 5833–5850 | 18 | — | &mut self | 1 | 1 | `sync_reveal_to_active_cursor` | — |
| 5852–5872 | 21 | — | &mut self | 0 | 1 | `queue_active_caret_reveal_after_layout` | — |
| 5874–5881 | 8 | — | &mut self | 0 | 0 | `cancel_pending_caret_reveal` | — |
| 5883–5922 | 40 | — | &self | 1 | 1 | `active_caret_is_far_offscreen` | — |
| 5924–5968 | 45 | — | &mut self | 4 | 7 | `animate_far_offscreen_enter_to_caret` | 1 await |
| 5970–5980 | 11 | — | &mut self | 0 | 0 | `ensure_active_caret_visible` | Keep keyboard-driven caret navigation inside the editor viewport. The paint-ready |
| 5982–5990 | 9 | — | &mut self | 0 | 0 | `ensure_active_caret_visible_after_edit` | Deferred finish for an edit-driven reveal. |
| 5992–6093 | 102 | — | &mut self | 10 | 7 | `reveal_active_caret` | — |
| 6095–6168 | 74 | — | &mut self | 4 | 4 | `move_vertical_caret_visual` | Move the caret by one *shaped visual row*, rather than one source line. The cache is |
| 6170–6186 | 17 | — | &mut self | 2 | 3 | `begin_rename_selected` | — |
| 6188–6227 | 40 | — | &mut self | 3 | 2 | `begin_rename_on` | — |
| 6229–6351 | 123 | — | &mut self | 29 | 5 | `handle_rename_key` | — |
| 6353–6362 | 10 | — | &self | 0 | 1 | `copy_rename_selection` | — |
| 6364–6374 | 11 | — | &mut self | 0 | 3 | `cut_rename_selection` | — |
| 6376–6386 | 11 | — | &mut self | 0 | 1 | `paste_rename_clipboard` | — |
| 6388–6395 | 8 | — | &mut self | 0 | 1 | `select_all_rename` | — |
| 6397–6433 | 37 | — | &self | 6 | 7 | `default_rename_stem` | — |
| 6435–6465 | 31 | — | &mut self | 2 | 1 | `focus_editor_body_start` | Put the caret at the start of the note body and bring the viewport with it. |
| 6467–6561 | 95 | — | &mut self | 10 | 2 | `commit_rename` | — |
| 6563–6636 | 74 | — | &mut self | 6 | 5 | `begin_file_operation` | — |
| 6638–6652 | 15 | — | &mut self | 2 | 2 | `advance_pending_file_operation` | — |
| 6654–6664 | 11 | — | &mut self | 1 | 1 | `cancel_pending_file_operation_for` | — |
| 6666–6685 | 20 | — | &mut self | 0 | 1 | `arm_pending_rename_preview` | Arm the optimistic name a rename shows until its reconcile lands. |
| 6687–6800 | 114 | — | &mut self | 14 | 6 | `spawn_file_operation` | — |
| 6802–6815 | 14 | — | &mut self | 1 | 5 | `begin_move` | 1 await |
| 6817–6855 | 39 | — | &mut self | 3 | 3 | `finish_move_destination` | — |
| 6857–6878 | 22 | — | &mut self | 0 | 1 | `begin_trash` | — |
| 6880–6895 | 16 | — | &mut self | 1 | 2 | `reveal_in_file_manager` | — |
| 6897–6906 | 10 | — | &mut self | 0 | 0 | `on_rename_selected` | — |
| 6908–6919 | 12 | — | &mut self | 3 | 1 | `handle_search_key` | — |
| 6921–6991 | 71 | — | &mut self | 14 | 2 | `handle_global_search_key` | — |
| 6993–6995 | 3 | — | &self | 0 | 0 | `vault_switcher_accepts_platform_input` | — |
| 6997–7003 | 7 | — | &self | 1 | 1 | `normalized_vault_switcher_utf16_range` | — |
| 7005–7017 | 13 | — | &self | 1 | 2 | `vault_switcher_caret_utf16` | — |
| 7019–7026 | 8 | — | &mut self | 0 | 0 | `set_vault_switcher_selection` | — |
| 7028–7075 | 48 | — | &mut self | 4 | 2 | `replace_vault_switcher_text` | — |
| 7077–7171 | 95 | — | &mut self | 16 | 9 | `handle_vault_switcher_key` | — |
| 7173–7175 | 3 | — | &self | 0 | 0 | `search_accepts_platform_input` | — |
| 7177–7186 | 10 | — | &self | 0 | 0 | `search_captures_keyboard` | Whether the search surface currently owns the keyboard. |
| 7188–7194 | 7 | — | &self | 1 | 1 | `normalized_search_input_utf16_range` | — |
| 7196–7208 | 13 | — | &self | 1 | 2 | `search_input_caret_utf16` | — |
| 7210–7217 | 8 | — | &mut self | 0 | 0 | `set_search_input_selection` | — |
| 7219–7242 | 24 | — | &self | 2 | 2 | `search_input_utf16_for_point` | — |
| 7244–7285 | 42 | — | &mut self | 4 | 6 | `begin_search_input_pointer` | — |
| 7287–7294 | 8 | — | &self | 0 | 0 | `search_input_word_utf16` | The UTF-16 range of the word under `caret_utf16` in the sidebar search field. |
| 7296–7316 | 21 | — | &mut self | 2 | 1 | `update_search_input_drag` | Extend the sidebar search selection while the left button is held. |
| 7318–7320 | 3 | — | &mut self | 0 | 0 | `end_search_input_drag` | — |
| 7334–7342 | 9 | — | &self | 4 | 1 | `filter_field` | The field `target` names. |
| 7344–7351 | 8 | — | &mut self | 4 | 1 | `filter_field_mut` | — |
| 7353–7361 | 9 | — | &mut self | 0 | 0 | `sync_read_aloud_proxy` | Copy the proxy field's text into the setting it edits. |
| 7363–7374 | 12 | — | &mut self | 0 | 0 | `commit_read_aloud_proxy` | Write the proxy setting to disk. |
| 7376–7387 | 12 | — | &mut self | 1 | 1 | `release_read_aloud_proxy_field` | Take the keyboard away from the proxy field and record what was typed. |
| 7389–7398 | 10 | — | &self | 0 | 1 | `active_filter_target` | Which filter owns the keyboard, if either. |
| 7400–7402 | 3 | — | &self | 0 | 0 | `filter_accepts_platform_input` | — |
| 7404–7414 | 11 | — | &self | 0 | 0 | `sidebar_filter_folded` | The sidebar filter's query in the one form both sidebar views compare against: trimmed and |
| 7416–7419 | 4 | — | &self | 0 | 0 | `filter_bounds_for` | Where `target`'s text was painted, for point-to-offset mapping. |
| 7421–7455 | 35 | — | &self | 2 | 2 | `filter_utf16_for_point` | The UTF-16 offset under `point` in `target`'s field, by walking the query at the size it was |
| 7457–7477 | 21 | — | &mut self | 2 | 1 | `focus_filter` | Give one filter the keyboard and take it away from every other text surface. |
| 7479–7488 | 10 | — | &mut self | 1 | 1 | `release_filter_fields` | Take the keyboard away from both filter fields. |
| 7490–7531 | 42 | — | &mut self | 4 | 6 | `begin_filter_pointer` | — |
| 7533–7555 | 23 | — | &mut self | 2 | 1 | `update_filter_drag` | Extend `target`'s selection while the left button is held. |
| 7557–7559 | 3 | — | &mut self | 0 | 0 | `end_filter_drag` | — |
| 7561–7563 | 3 | — | &mut self | 0 | 0 | `move_filter_caret` | — |
| 7565–7568 | 4 | — | &mut self | 0 | 0 | `move_filter_caret_to_edge` | — |
| 7570–7585 | 16 | — | &mut self | 1 | 1 | `replace_filter_text` | — |
| 7587–7596 | 10 | — | &mut self | 2 | 2 | `delete_filter_text` | — |
| 7598–7608 | 11 | — | &mut self | 2 | 1 | `clear_filter` | The cross on the right of a field: empty it, keep the keyboard. |
| 7610–7664 | 55 | — | &mut self | 11 | 4 | `handle_filter_key` | — |
| 7666–7672 | 7 | — | &self | 0 | 1 | `copy_filter_selection` | — |
| 7674–7681 | 8 | — | &mut self | 0 | 1 | `cut_filter_selection` | — |
| 7683–7691 | 9 | — | &mut self | 1 | 1 | `paste_filter_clipboard` | — |
| 7693–7696 | 4 | — | &mut self | 0 | 0 | `select_all_filter` | — |
| 7698–7715 | 18 | — | &self | 1 | 3 | `search_input_adjacent_caret_utf16` | — |
| 7717–7741 | 25 | — | &mut self | 5 | 3 | `move_search_input_caret` | — |
| 7743–7758 | 16 | — | &mut self | 3 | 2 | `move_search_input_caret_to_edge` | — |
| 7760–7776 | 17 | — | &mut self | 3 | 2 | `search_query_mutated` | — |
| 7778–7788 | 11 | — | &mut self | 2 | 2 | `apply_search_input_history` | — |
| 7790–7841 | 52 | — | &mut self | 5 | 3 | `replace_search_input_text` | — |
| 7843–7861 | 19 | — | &mut self | 2 | 3 | `delete_search_input_text` | — |
| 7863–7973 | 111 | — | &mut self | 22 | 4 | `handle_spotlight_key` | — |
| 7975–7981 | 7 | — | &self | 3 | 1 | `current_search_len` | — |
| 7983–8002 | 20 | — | &mut self | 2 | 1 | `move_global_search_selection` | Move the sidebar search selection by `delta`, loading the page it lands on. |
| 8004–8023 | 20 | — | &mut self | 0 | 0 | `close_spotlight` | — |
| 8025–8035 | 11 | — | &mut self | 0 | 0 | `invalidate_search_dispatch` | — |
| 8037–8050 | 14 | — | &mut self | 3 | 2 | `search_as_typed` | — |
| 8052–8066 | 15 | — | &mut self | 3 | 2 | `accept_search_suggestion` | — |
| 8068–8084 | 17 | — | &mut self | 3 | 2 | `search_options_changed` | — |
| 8086–8091 | 6 | — | &mut self | 0 | 0 | `toggle_loose_search` | — |
| 8093–8096 | 4 | — | &mut self | 0 | 0 | `toggle_regex_search` | — |
| 8098–8101 | 4 | — | &mut self | 0 | 0 | `toggle_search_case` | — |
| 8103–8106 | 4 | — | &mut self | 0 | 0 | `toggle_search_whole_word` | — |
| 8108–8117 | 10 | — | &self | 0 | 0 | `is_temporary_workspace` | Whether this window's workspace is InkVault's managed Temporary-files workspace. |
| 8119–8155 | 37 | — | &self | 0 | 4 | `external_entry_statuses` | The managed external entries as `path -> (effective status, virtual display name)`. |
| 8157–8190 | 34 | — | &mut self | 4 | 2 | `reobserve_external_existence_if_stale` | Re-check that the mirrors and their external sources still exist, at most once per `floor`. |
| 8192–8198 | 7 | — | &self | 0 | 1 | `external_display_name_for_path` | — |
| 8200–8204 | 5 | — | &self | 0 | 0 | `display_name_for_path` | — |
| 8206–8217 | 12 | — | &self | 0 | 3 | `document_language_for_path` | — |
| 8219–8224 | 6 | — | &self | 0 | 1 | `display_name_for_search_path` | — |
| 8226–8236 | 11 | — | &self | 1 | 2 | `display_path_item_detail` | — |
| 8238–8273 | 36 | — | &mut self | 3 | 3 | `refresh_external_quick_open_items` | — |
| 8275–8425 | 151 | — | &mut self | 12 | 5 | `refresh_spotlight_fast` | — |
| 8427–8469 | 43 | — | &mut self | 5 | 2 | `refresh_global_search_fast` | — |
| 8471–8479 | 9 | — | &mut self | 0 | 0 | `enter_spotlight_scope` | — |
| 8481–8509 | 29 | — | &mut self | 0 | 1 | `enter_current_file_spotlight_scope` | — |
| 8511–8520 | 10 | — | &mut self | 0 | 0 | `leave_spotlight_scope` | — |
| 8522–8560 | 39 | — | &mut self | 11 | 2 | `execute_spotlight_command` | — |
| 8562–8674 | 113 | — | &mut self | 14 | 5 | `activate_search_selection` | — |
| 8676–8725 | 50 | — | &mut self | 3 | 3 | `apply_pending_search_jump` | — |
| 8727–8856 | 130 | — | &mut self | 15 | 5 | `maybe_dispatch_search` | — |
| 8858–8996 | 139 | — | &mut self | 16 | 9 | `apply_search_result` | — |
| 8998–9043 | 46 | — | &mut self | 3 | 2 | `maybe_dispatch_search_highlights` | — |
| 9045–9072 | 28 | — | &mut self | 2 | 1 | `apply_search_highlight_result` | — |
| 9074–9083 | 10 | — | &mut self | 0 | 0 | `clear_search_highlights` | — |
| 9085–9090 | 6 | — | &self | 0 | 0 | `caret_offset_after_edit` | The active document's caret offset, for anchoring a reveal on the text an edit just wrote. |
| 9092–9117 | 26 | — | &mut self | 1 | 1 | `reveal_editor_source_offset` | Bring `offset` into view, centred, unless the row it sits on is already on screen. |
| 9119–9140 | 22 | — | &self | 0 | 1 | `editor_source_line_is_on_screen` | Whether the block holding `source_line` is inside the editor viewport, whole. |
| 9142–9196 | 55 | — | &mut self | 6 | 4 | `open_link_at` | Activate the link under `offset`, returning whether there was a link there at all. |
| 9198–9211 | 14 | — | &mut self | 1 | 1 | `on_open_link` | — |
| 9213–9215 | 3 | — | &mut self | 0 | 0 | `on_open_settings` | — |
| 9217–9224 | 8 | — | &mut self | 0 | 0 | `on_open_vault_manager` | — |
| 9226–9230 | 5 | — | &mut self | 1 | 1 | `on_zoom_in` | — |
| 9232–9236 | 5 | — | &mut self | 1 | 1 | `on_zoom_out` | — |
| 9238–9242 | 5 | — | &mut self | 1 | 1 | `on_zoom_reset` | — |
| 9244–9274 | 31 | — | &self | 0 | 0 | `zoom_shortcut_targets_editor` | Whether `Cmd`+`=` / `-` / `0` is meant for the note text rather than the application shell. |
| 9276–9284 | 9 | — | &mut self | 0 | 0 | `step_editor_font_size` | Resize the note text by `delta` points. |
| 9286–9301 | 16 | — | &mut self | 1 | 1 | `set_editor_font_size` | — |
| 9303–9322 | 20 | — | &mut self | 1 | 2 | `toggle_reading_mode` | — |
| 9324–9340 | 17 | — | &mut self | 1 | 2 | `toggle_show_markdown_source` | — |
| 9342–9363 | 22 | — | &mut self | 1 | 2 | `toggle_read_only_mode` | Turn the global read-only lock on or off. |
| 9365–9378 | 14 | — | &mut self | 1 | 2 | `toggle_editor_width_mode` | — |
| 9380–9391 | 12 | — | &self | 0 | 0 | `editor_is_read_only` | Whether the editor refuses every change right now. |
| 9393–9405 | 13 | — | — | 0 | 1 | `keystroke_attempts_edit` | — |
| 9407–9423 | 17 | — | &mut self | 2 | 3 | `show_read_only_edit_notice` | The alert shown when a change is refused because the editor is locked. |
| 9425–9433 | 9 | — | &mut self | 0 | 0 | `reset_minimap_for_navigation` | — |
| 9435–9457 | 23 | — | &mut self | 2 | 2 | `apply_minimap_result` | — |
| 9459–9538 | 80 | — | &mut self | 9 | 3 | `maybe_dispatch_minimap` | — |
| 9540–9546 | 7 | — | &self | 0 | 0 | `minimap_effective_max_columns` | — |
| 9548–9565 | 18 | — | &self | 4 | 2 | `minimap_should_reserve` | — |
| 9567–9590 | 24 | — | &self | 1 | 2 | `editor_auto_minimap_line_count` | The active document's source line count, decided **synchronously** (iteration 73). |
| 9592–9670 | 79 | — | &self | 2 | 1 | `minimap_viewport_rows` | The minimap band's rows: `(the row the viewport starts at, how many rows the viewport shows)`. |
| 9672–9684 | 13 | — | &self | 0 | 2 | `minimap_scroll_progress` | The editor scrollbar's own progress -- `0.0` at the top of the note, `1.0` at its bottom. |
| 9686–9697 | 12 | — | &self | 0 | 0 | `minimap_bottom_padding_units` | The editor's own bottom padding, in editor body rows. |
| 9699–9717 | 19 | — | &mut self | 1 | 1 | `scroll_editor_to_source_line` | — |
| 9719–9740 | 22 | — | &mut self | 1 | 1 | `scroll_editor_to_list_offset` | Put `offset` at the top of the viewport, exactly — block and pixel offset into that block. |
| 9742–9770 | 29 | — | &mut self | 0 | 0 | `scroll_editor_to_source_line_centred` | Scroll so the hit lands in the middle of the viewport rather than at its top edge. |
| 9772–9797 | 26 | — | &self | 1 | 1 | `centred_scroll_row_offset` | How much the centred pull-up has to be shortened so the hit's own **row** lands in the middle. |
| 9799–9839 | 41 | — | &self | 1 | 2 | `centre_editor_list_on_top` | Pull the viewport up by half its own height, so the row at its top edge lands in the middle. |
| 9841–9883 | 43 | — | &self | 1 | 1 | `editor_row_offset_in_block` | How far the visual row holding `offset` sits below the top of the block it is in, in pixels. |
| 9885–9906 | 22 | — | &self | 1 | 1 | `editor_block_for_offset` | The block that presents the source byte `offset`, and the source line the list addresses it |
| 9908–9913 | 6 | — | &mut self | 0 | 0 | `sync_editor_top_anchor` | Re-read the viewport's top row after a scroll moved it behind the anchor's back. |
| 9915–9926 | 12 | — | &mut self | 0 | 0 | `cancel_editor_scroll_tween` | Drop any in-flight editor scroll animation. |
| 9928–9939 | 12 | — | &mut self | 0 | 0 | `request_animated_editor_scroll` | Queue an animated move of the editor viewport to `target_source_line`. |
| 9941–9968 | 28 | — | &mut self | 1 | 1 | `request_animated_editor_scroll_to_offset` | Queue an animated move that lands `target` at the top of the viewport, exactly. |
| 9970–9978 | 9 | — | &mut self | 0 | 0 | `request_animated_editor_scroll_centred` | Queue an animated move that lands `target_source_line` in the middle of the viewport, with |
| 9980–9997 | 18 | — | &mut self | 1 | 1 | `request_editor_scroll_tween` | — |
| 9999–10077 | 79 | — | &mut self | 8 | 8 | `start_pending_editor_scroll_tween` | 1 await · Start the tween queued by [`Self::request_animated_editor_scroll`], if there is one. |
| 10079–10105 | 27 | — | &mut self | 2 | 2 | `scroll_editor_from_minimap_wheel` | — |
| 10107–10173 | 67 | — | &mut self | 2 | 1 | `page_editor_viewport` | Move the editor by one page — the step a reader expects from `PageUp`/`PageDown`. |
| 10175–10191 | 17 | — | &self | 0 | 1 | `editor_page_row_height` | The height of one line of body text, in pixels. |
| 10193–10210 | 18 | — | &self | 0 | 0 | `editor_page_metric_row_height` | The settings-derived estimate of one line's height, in pixels. |
| 10212–10233 | 22 | — | &self | 3 | 2 | `editor_measured_row_height` | The most common height among the item boxes the previous frame painted, in pixels. |
| 10235–10238 | 4 | — | &self | 0 | 0 | `editor_page_overlap_px` | How much of the previous screen a page turn keeps on screen, in pixels. |
| 10240–10248 | 9 | — | &self | 0 | 0 | `editor_page_step_px` | One page, in pixels: the distance the viewport top travels on a page turn. |
| 10250–10280 | 31 | — | &self | 1 | 1 | `editor_page_path` | The straight pixel line this turn travels, or `None` when it has no measured travel to make. |
| 10282–10293 | 12 | — | &self | 0 | 2 | `editor_pointer_rows_are_current` | Whether `editor_pointer_rows` describes the screen the reader is looking at. |
| 10295–10331 | 37 | — | &self | 4 | 3 | `editor_page_target` | The position one page away in `direction` (`> 0` is down), or `None` when there is no move. |
| 10333–10359 | 27 | — | &self | 1 | 1 | `editor_page_down_target` | The page down target: one screen on from the reader, as a content distance. |
| 10361–10398 | 38 | — | &self | 2 | 2 | `editor_page_metric_target` | A page step in the line metric, for when there is no measured frame to step from. |
| 10400–10416 | 17 | — | &self | 1 | 3 | `editor_page_base_line` | The source line the viewport top is on, for a step that has no measured frame to read. |
| 10418–10427 | 10 | — | &self | 0 | 2 | `editor_page_anchor_is_current` | Whether the last remembered page position is where the reader is. |
| 10429–10445 | 17 | — | &self | 1 | 1 | `editor_page_remembered_target` | The remembered position one page up, if the history still describes where the reader is. |
| 10447–10492 | 46 | — | &mut self | 6 | 3 | `record_editor_page_target` | Record where a page turn is taking the reader, so the way back is a position and not a guess. |
| 10494–10504 | 11 | — | &self | 0 | 1 | `editor_page_history_is_stale` | Whether the page history was built against geometry that no longer exists. |
| 10506–10523 | 18 | — | &mut self | 2 | 1 | `settle_editor_page_history` | Settle the page history once the turn in flight has landed. |
| 10525–10547 | 23 | — | &self | 2 | 1 | `editor_page_controls_enabled` | Which of the page controls can still move the viewport — the pair's enabled state. |
| 10549–10557 | 9 | — | &self | 0 | 0 | `minimap_band_scale` | The band's share of the panel, `H_slider / H_view`, from the one geometry the painter uses. |
| 10559–10572 | 14 | — | &self | 0 | 0 | `scrollbar_track_progress` | The scroll progress a press at `click_fraction` of a scrollbar-height column asks for. |
| 10574–10588 | 15 | — | &self | 0 | 0 | `minimap_band_geometry` | `(panel rows, the scrollbar's progress, band rows, map offset rows)` -- the one geometry. |
| 10590–10594 | 5 | — | &self | 0 | 1 | `minimap_total_rows` | — |
| 10596–10600 | 5 | — | &self | 0 | 1 | `minimap_pointer_ratio` | — |
| 10602–10656 | 55 | — | &mut self | 3 | 4 | `begin_minimap_gesture` | — |
| 10658–10702 | 45 | — | &mut self | 4 | 1 | `update_minimap_drag` | — |
| 10704–10718 | 15 | — | &mut self | 1 | 1 | `finish_minimap_gesture` | — |
| 10720–10729 | 10 | — | &self | 0 | 3 | `editor_is_historical_preview` | — |
| 10731–10758 | 28 | — | &self | 1 | 2 | `live_position_for_historical_offset` | — |
| 10760–10773 | 14 | — | &self | 2 | 2 | `current_editor_top_source_line` | — |
| 10775–10796 | 22 | — | &mut self | 2 | 2 | `maybe_autosave` | — |
| 10798–10847 | 50 | — | &mut self | 2 | 2 | `queue_save` | — |
| 10849–11127 | 279 | — | &mut self | 31 | 8 | `apply_save_result` | — |
| 11129–11220 | 92 | — | &mut self | 9 | 4 | `request_vault_switch` | — |
| 11222–11236 | 15 | — | &mut self | 2 | 2 | `advance_pending_vault_switch` | — |
| 11238–11248 | 11 | — | &mut self | 1 | 1 | `cancel_pending_vault_switch_for` | — |
| 11250–11324 | 75 | — | &mut self | 4 | 7 | `spawn_workspace_switch` | 1 await |
| 11326–11339 | 14 | — | &mut self | 1 | 5 | `begin_open_vault` | 1 await |
| 11341–11343 | 3 | — | &mut self | 0 | 0 | `on_open_vault` | — |
| 11345–11365 | 21 | — | &mut self | 3 | 2 | `ensure_manual_tree_order_seeded` | — |
| 11367–11387 | 21 | — | &mut self | 3 | 2 | `ensure_manual_flat_file_order_seeded` | — |
| 11389–11427 | 39 | — | &mut self | 6 | 2 | `rewrite_vault_metadata_path_prefix` | — |
| 11429–11458 | 30 | — | &mut self | 3 | 2 | `remove_vault_metadata_path_prefix` | — |
| 11460–11512 | 53 | — | &mut self | 1 | 5 | `place_manual_tree_path_after` | — |
| 11514–11548 | 35 | — | &mut self | 2 | 3 | `place_manual_flat_file_path_after` | — |
| 11550–11576 | 27 | — | &mut self | 4 | 4 | `reconcile_manual_created_paths` | — |
| 11578–11590 | 13 | — | &mut self | 0 | 0 | `begin_tree_drag_candidate` | — |
| 11592–11608 | 17 | — | &mut self | 3 | 1 | `update_tree_drag` | — |
| 11610–11710 | 101 | — | &mut self | 12 | 4 | `finish_tree_drag` | — |
| 11712–11720 | 9 | — | &mut self | 2 | 1 | `persist_vault_metadata` | — |
| 11722–11748 | 27 | — | &mut self | 0 | 3 | `persist_vault_presentation` | — |
| 11750–11760 | 11 | — | &mut self | 1 | 1 | `persist_app_settings` | — |
| 11762–11770 | 9 | — | &mut self | 1 | 1 | `set_sidebar_visible` | — |
| 11772–11787 | 16 | — | &mut self | 1 | 1 | `show_file_tree` | — |
| 11789–11795 | 7 | — | &mut self | 0 | 0 | `show_flat_files` | — |
| 11797–11821 | 25 | — | &mut self | 3 | 2 | `enter_sidebar_file_view` | What showing a file panel means for the list's scroll: follow centres, otherwise the reader's |
| 11823–11855 | 33 | — | &mut self | 4 | 3 | `set_sidebar_sort` | — |
| 11857–11859 | 3 | — | &mut self | 0 | 0 | `toggle_sidebar` | — |
| 11861–11868 | 8 | — | &mut self | 0 | 0 | `on_toggle_editor_focus` | — |
| 11870–11872 | 3 | — | &mut self | 0 | 0 | `on_toggle_sidebar` | — |
| 11874–11890 | 17 | — | &mut self | 1 | 1 | `toggle_vault_switcher` | — |
| 11892–11901 | 10 | — | &mut self | 1 | 1 | `close_vault_switcher` | — |
| 11903–11910 | 8 | — | &mut self | 0 | 0 | `open_known_vault` | — |
| 11912–11925 | 14 | — | &mut self | 0 | 4 | `open_vault_manager` | — |
| 11927–11952 | 26 | — | &mut self | 1 | 4 | `open_settings` | — |
| 11954–11960 | 7 | — | &mut self | 1 | 1 | `close_settings` | — |
| 11962–11965 | 4 | — | &mut self | 0 | 0 | `begin_sidebar_resize` | — |
| 11967–11977 | 11 | — | &self | 0 | 0 | `sidebar_resize_owns_cursor` | True while the sidebar resize affordance owns the pointer cursor: the pointer is inside the |
| 11979–11991 | 13 | — | &mut self | 2 | 1 | `update_sidebar_resize` | — |
| 11993–12000 | 8 | — | &mut self | 1 | 1 | `end_sidebar_resize` | — |
| 12002–12011 | 10 | — | &self | 0 | 0 | `right_pane_visible` | Whether the right pane is showing. |
| 12013–12016 | 4 | — | &mut self | 0 | 0 | `toggle_right_pane` | — |
| 12018–12036 | 19 | — | &mut self | 2 | 2 | `set_right_pane_visible` | — |
| 12038–12045 | 8 | — | &mut self | 0 | 0 | `request_outline_center` | Ask the outline to bring the caret's heading into the middle of the pane. |
| 12047–12061 | 15 | — | &mut self | 1 | 1 | `set_right_pane_mode` | Switch the pane's mode. |
| 12063–12071 | 9 | — | &mut self | 0 | 0 | `begin_right_pane_resize` | — |
| 12073–12077 | 5 | — | &self | 0 | 0 | `right_pane_resize_owns_cursor` | See `sidebar_resize_owns_cursor` — the pane's band straddles the seam, so half of it lies over |
| 12079–12093 | 15 | — | &mut self | 2 | 1 | `update_right_pane_resize` | — |
| 12095–12103 | 9 | — | &mut self | 1 | 1 | `end_right_pane_resize` | — |
| 12105–12115 | 11 | — | &self | 0 | 0 | `editor_scrollbar_row_height` | The row height the editor's scrollbar geometry is expressed in. |
| 12117–12129 | 13 | — | &self | 0 | 0 | `editor_block_line_height` | One source line of `block_index` as that block **really paints it**, in pixels. |
| 12131–12142 | 12 | — | &self | 0 | 1 | `editor_block_line_metric` | The line height the scrollbar's two directions must agree on for `block_index`: the block's |
| 12144–12153 | 10 | — | &self | 0 | 1 | `editor_scroll_owned_by_hand` | Whether a hand is dragging the editor's scroll right now — the editor's own thumb, or the |
| 12155–12162 | 8 | — | &self | 1 | 2 | `editor_position_authority` | Which source should name the editor viewport's top in this frame's scrollbar geometry. |
| 12164–12226 | 63 | — | &self | 3 | 4 | `editor_scrollbar_units` | — |
| 12228–12307 | 80 | — | &self | 8 | 3 | `editor_scrollbar_observed_units` | — |
| 12309–12378 | 70 | — | &self | 3 | 3 | `editor_scrollbar_target_offset` | — |
| 12380–12551 | 172 | — | &self | 17 | 4 | `scrollbar_metrics` | Returns `(origin_y, viewport_height, visible_fraction, progress)`. |
| 12553–12575 | 23 | — | &mut self | 0 | 1 | `begin_scrollbar_drag` | — |
| 12577–12607 | 31 | — | &mut self | 1 | 2 | `jump_scrollbar_from_pointer` | A press on the empty scrollbar track goes to the clicked position, animated through the |
| 12609–12639 | 31 | — | &mut self | 5 | 2 | `arm_scrollbar_drag` | Record that the pointer now owns the thumb, and tell the surface it is being dragged. |
| 12641–12731 | 91 | — | &mut self | 9 | 3 | `apply_scrollbar_progress` | Move the surface `kind` scrolls to `target_progress` (0.0 is the top, 1.0 the bottom). |
| 12733–12790 | 58 | — | &mut self | 3 | 6 | `animate_editor_scroll_to_progress` | 1 await · Travel the editor to `target_progress` through the editor's own scroll tween. |
| 12792–12821 | 30 | — | &mut self | 2 | 1 | `update_scrollbar_drag` | — |
| 12823–12835 | 13 | — | &mut self | 5 | 1 | `end_scrollbar_drag` | — |
| 12837–12917 | 81 | — | &self | 5 | 4 | `render_scrollbar` | — |
| 12918–12945 | 28 | — | &mut self | 1 | 1 | `on_quick_open` | — |
| 12946–12969 | 24 | — | &mut self | 1 | 1 | `activate_global_search` | — |
| 12971–12973 | 3 | — | &mut self | 0 | 0 | `on_search_all` | — |
| 12974–13014 | 41 | — | &mut self | 3 | 4 | `spawn_external_export_target` | — |
| 13016–13019 | 4 | — | &mut self | 0 | 0 | `spawn_external_export` | — |
| 13021–13073 | 53 | — | &mut self | 6 | 8 | `on_save_note` | 1 await |
| 13075–13082 | 8 | — | &mut self | 1 | 2 | `on_undo` | — |
| 13083–13090 | 8 | — | &mut self | 1 | 2 | `on_redo` | — |
| 13092–13101 | 10 | — | &self | 0 | 0 | `formatting_targets_editor` | — |
| 13103–13126 | 24 | — | &self | 1 | 2 | `markdown_formatting_document` | The document a Markdown formatting command may edit, if there is one. |
| 13128–13150 | 23 | — | &mut self | 2 | 3 | `apply_markdown_wrap` | — |
| 13152–13177 | 26 | — | &mut self | 2 | 3 | `apply_markdown_separator` | `Cmd+Alt+H`: insert a thematic break as its own paragraph, with a blank line above and |
| 13179–13201 | 23 | — | &mut self | 2 | 3 | `apply_markdown_heading` | — |
| 13203–13230 | 28 | — | &mut self | 2 | 3 | `apply_markdown_code_block` | `Cmd+§`: fence the selection, or the current line when nothing is selected. |
| 13232–13234 | 3 | — | &mut self | 0 | 0 | `on_toggle_bold` | — |
| 13236–13238 | 3 | — | &mut self | 0 | 0 | `on_toggle_italic` | — |
| 13240–13247 | 8 | — | &mut self | 0 | 0 | `on_toggle_strikethrough` | — |
| 13249–13256 | 8 | — | &mut self | 0 | 0 | `on_toggle_inline_code` | — |
| 13258–13265 | 8 | — | &mut self | 0 | 0 | `on_toggle_code_block` | — |
| 13267–13269 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_1` | — |
| 13271–13273 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_2` | — |
| 13275–13277 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_3` | — |
| 13279–13281 | 3 | — | &mut self | 0 | 0 | `on_insert_separator` | — |
| 13282–13299 | 18 | — | &mut self | 1 | 1 | `copy_editor_selection` | — |
| 13301–13329 | 29 | — | &mut self | 2 | 1 | `cut_editor_selection` | — |
| 13331–13340 | 10 | — | &self | 1 | 1 | `vault_switcher_selected_text` | — |
| 13342–13348 | 7 | — | &self | 0 | 1 | `copy_vault_switcher_selection` | — |
| 13350–13360 | 11 | — | &mut self | 0 | 1 | `cut_vault_switcher_selection` | — |
| 13362–13370 | 9 | — | &mut self | 1 | 1 | `paste_vault_switcher_clipboard` | — |
| 13372–13378 | 7 | — | &mut self | 0 | 0 | `select_all_vault_switcher` | — |
| 13380–13388 | 9 | — | &self | 1 | 1 | `search_input_selected_text` | — |
| 13390–13396 | 7 | — | &self | 0 | 1 | `copy_search_input_selection` | — |
| 13398–13404 | 7 | — | &mut self | 0 | 1 | `cut_search_input_selection` | — |
| 13406–13412 | 7 | — | &mut self | 0 | 1 | `paste_search_input_clipboard` | — |
| 13414–13420 | 7 | — | &mut self | 0 | 0 | `select_all_search_input` | — |
| 13422–13432 | 11 | — | &mut self | 0 | 0 | `paste_editor_clipboard` | Standard paste: insert the clipboard's rich flavour as Markdown where the platform can read |
| 13434–13437 | 4 | — | &mut self | 0 | 0 | `paste_editor_clipboard_literal` | `Shift+Cmd+V`: the escape hatch that skips conversion entirely. |
| 13439–13473 | 35 | — | &mut self | 3 | 2 | `paste_editor_clipboard_inner` | — |
| 13475–13490 | 16 | — | &mut self | 1 | 1 | `select_all_editor` | — |
| 13492–13509 | 18 | — | &mut self | 6 | 6 | `on_copy` | — |
| 13510–13527 | 18 | — | &mut self | 6 | 6 | `on_cut` | — |
| 13528–13545 | 18 | — | &mut self | 6 | 6 | `on_paste` | — |
| 13546–13566 | 21 | — | &mut self | 6 | 6 | `on_paste_plain_text` | `Shift+Cmd+V`. Every input surface pastes literally here: the escape hatch is about the |
| 13567–13586 | 20 | — | &mut self | 6 | 6 | `on_select_all` | — |
| 13587–13650 | 64 | — | &mut self | 8 | 5 | `edit_history` | — |
| 13651–13668 | 18 | — | &mut self | 1 | 1 | `request_close_other_tabs` | Close the tabs "Close Others" would close, keeping `anchor`. |
| 13670–13680 | 11 | — | &mut self | 0 | 1 | `request_close_tabs_to_the_right` | Close the tabs "Close to the Right" would close, starting after `anchor`. |
| 13682–13720 | 39 | — | &mut self | 5 | 3 | `request_close_tabs` | Run a bulk close through [`Self::request_close_tab`] once per candidate. |
| 13722–13738 | 17 | — | &mut self | 2 | 2 | `toggle_tab_lock` | Flip one tab's lock and persist the strip. |
| 13740–13760 | 21 | — | &mut self | 3 | 1 | `set_tab_color` | Set or clear one tab's colour label and persist the strip. |
| 13765–13814 | 50 | — | &mut self | 7 | 5 | `request_close_tab` | — |
| 13816–13837 | 22 | — | &mut self | 2 | 4 | `close_pending_tabs_for_document` | — |
| 13839–13844 | 6 | — | &mut self | 0 | 1 | `on_close_tab` | — |
| 13846–13848 | 3 | — | &mut self | 0 | 0 | `on_next_tab` | — |
| 13850–13852 | 3 | — | &mut self | 0 | 0 | `on_previous_tab` | — |
| 13854–13868 | 15 | — | &mut self | 1 | 1 | `cycle_tab` | Focus the neighbouring tab in the strip. |
| 13870–13874 | 5 | — | &mut self | 0 | 0 | `on_new_note` | — |
| 13875–13879 | 5 | — | &mut self | 0 | 0 | `on_new_folder` | — |
| 13880–13884 | 5 | — | &self | 0 | 0 | `spawn_create` | — |
| 13886–13894 | 9 | — | &self | 1 | 1 | `context_create_parent` | — |
| 13896–13973 | 78 | — | &self | 9 | 7 | `spawn_create_with_parent` | — |
| 13975–14003 | 29 | — | &mut self | 5 | 3 | `keep_mine` | — |
| 14005–14007 | 3 | — | &mut self | 0 | 0 | `on_keep_mine` | — |
| 14009–14032 | 24 | — | &mut self | 2 | 3 | `reload_disk` | — |
| 14034–14036 | 3 | — | &mut self | 0 | 0 | `on_reload_disk` | — |
| 14038–14070 | 33 | — | &mut self | 3 | 6 | `save_copy` | 1 await |
| 14072–14074 | 3 | — | &mut self | 0 | 0 | `on_save_copy` | — |
| 14076–14104 | 29 | — | &mut self | 5 | 2 | `close_tab` | — |
| 14106–14114 | 9 | — | &mut self | 1 | 1 | `prune_unreferenced_clean_documents` | — |
| 14116–14137 | 22 | — | &mut self | 0 | 3 | `sync_session_model` | — |
| 14139–14146 | 8 | — | &mut self | 2 | 1 | `schedule_session_write` | — |
| 14148–14156 | 9 | — | &mut self | 0 | 0 | `mark_session_dirty` | — |
| 14158–14217 | 60 | — | &mut self | 10 | 5 | `maybe_persist_session` | — |
| 14219–14228 | 10 | — | &mut self | 2 | 1 | `schedule_decorations_write` | — |
| 14230–14232 | 3 | — | &mut self | 0 | 0 | `mark_decorations_dirty` | — |
| 14234–14292 | 59 | — | &mut self | 10 | 5 | `maybe_persist_decorations` | — |
| 14294–14307 | 14 | — | &mut self | 1 | 1 | `set_tree_label` | — |
| 14309–14342 | 34 | — | &mut self | 2 | 1 | `sync_tree_list_rows` | — |
| 14344–14376 | 33 | — | &mut self | 2 | 1 | `sync_flat_list_rows` | — |
| 14378–14403 | 26 | — | &mut self | 3 | 3 | `expand_tree_ancestors_for_file` | — |
| 14405–14429 | 25 | — | &mut self | 2 | 1 | `request_sidebar_reveal_for_active_file` | — |
| 14431–14462 | 32 | — | &mut self | 1 | 1 | `disable_sidebar_follow_for_manual_scroll` | A wheel or a scrollbar drag over the file list is the reader taking the scroll back. |
| 14464–14479 | 16 | — | &mut self | 1 | 1 | `apply_deferred_session_dirty` | Perform a session capture+persist a scroll handler queued instead of performing. |
| 14481–14529 | 49 | — | &mut self | 2 | 5 | `install_sidebar_scroll_handlers` | Watch the two file lists for a scroll the reader performed. |
| 14531–14552 | 22 | — | &mut self | 3 | 3 | `toggle_sidebar_follow_active` | — |
| 14554–14574 | 21 | — | &mut self | 3 | 3 | `reveal_pending_tree_file` | — |
| 14576–14596 | 21 | — | &mut self | 3 | 3 | `reveal_pending_flat_file` | The same painted-surface question as [`Self::request_flat_previews`], for the same reason: the |
| 14598–14611 | 14 | — | &self | 1 | 2 | `flat_row_height` | The painted height of one flat-list row in the mode the settings currently select. |
| 14613–14704 | 92 | — | &mut self | 9 | 5 | `request_flat_previews` | 1 await · Keep the two-line flat list's preview cache warm for the rows on and near the screen. |
| 14706–14718 | 13 | — | &mut self | 1 | 2 | `restore_pending_tree_scroll` | — |
| 14720–14732 | 13 | — | &mut self | 1 | 2 | `restore_pending_flat_scroll` | — |
| 14734–14779 | 46 | — | &mut self | 5 | 3 | `capture_sidebar_view_state_model` | — |
| 14781–14793 | 13 | — | &mut self | 2 | 2 | `capture_sidebar_view_state_if_changed` | — |
| 14795–14802 | 8 | — | &self | 0 | 2 | `document_id_for_relative_path` | — |
| 14804–14818 | 15 | — | &self | 2 | 3 | `spawn_external_reconcile` | — |
| 14820–14856 | 37 | — | &mut self | 2 | 3 | `detach_removed_external_document` | — |
| 14858–14897 | 40 | — | &mut self | 4 | 3 | `remove_external_entry_now` | — |
| 14899–14920 | 22 | — | &mut self | 1 | 2 | `request_remove_external_entry` | — |
| 14922–14938 | 17 | — | &self | 3 | 2 | `managed_mirror_forced_base` | — |
| 14940–14943 | 4 | — | &mut self | 0 | 0 | `queue_managed_mirror_flush` | — |
| 14945–14955 | 11 | — | &mut self | 1 | 1 | `begin_external_remove_export` | — |
| 14957–15051 | 95 | — | &mut self | 13 | 6 | `confirm_external_close_save` | 1 await |
| 15053–15575 | 523 | — | &mut self | 28 | 11 | `render_tree` | — |
| 15577–16079 | 503 | — | &mut self | 18 | 10 | `render_flat_files` | — |
| 16081–16090 | 10 | — | &self | 0 | 2 | `ordered_activity_rail_system_keys` | — |
| 16092–16118 | 27 | — | &self | 0 | 2 | `ordered_activity_rail_plugin_commands` | — |
| 16120–16124 | 5 | — | &self | 0 | 2 | `activity_rail_insertion_line_for` | — |
| 16126–16132 | 7 | — | &mut self | 0 | 0 | `begin_activity_rail_drag` | — |
| 16134–16150 | 17 | — | &mut self | 3 | 1 | `update_activity_rail_drag` | — |
| 16152–16178 | 27 | — | &mut self | 3 | 1 | `finish_activity_rail_gesture` | Finish a rail pointer gesture over `target`. Returns true only for an ordinary click on |
| 16180–16206 | 27 | — | &mut self | 6 | 2 | `reorder_activity_rail_item` | — |
| 16208–16216 | 9 | — | &mut self | 0 | 0 | `begin_tab_drag_candidate` | Record a tab-strip press as a drag candidate (iteration 73, item 8). |
| 16218–16235 | 18 | — | &mut self | 3 | 1 | `update_tab_drag` | Promote the candidate to a real drag once the pointer has travelled far enough. |
| 16237–16247 | 11 | — | &self | 0 | 1 | `tab_insertion_before` | Whether the insertion line is painted against `tab_id`'s leading edge. |
| 16249–16274 | 26 | pub(super) | &mut self | 3 | 3 | `set_tab_drag_hover` | Remember which tab the pointer is over, so the insertion line has one place to be. |
| 16276–16301 | 26 | — | &mut self | 3 | 2 | `finish_tab_drag` | Finish a tab-strip gesture over `target`. Returns true only when a reorder was performed, so |
| 16303–16317 | 15 | — | &self | 0 | 0 | `render_sidebar_filter` | The sidebar: the panel only. |
| 16319–16506 | 188 | — | &self | 5 | 5 | `render_filter_field` | One filter field, as a row `row_height` tall. |
| 16508–16691 | 184 | — | &mut self | 9 | 8 | `render_sidebar` | — |
| 16693–16785 | 93 | — | &mut self | 2 | 3 | `render_right_pane` | The right pane: header, mode body, mode switcher, and the resize band on its left edge. |
| 16787–16808 | 22 | — | &self | 1 | 1 | `render_right_pane_header` | The strip at the top of the pane. |
| 16810–16824 | 15 | — | &mut self | 2 | 2 | `render_right_pane_body` | Turn the selected mode into the content the pane frames. |
| 16826–16830 | 5 | — | &mut self | 1 | 1 | `right_pane_content` | — |
| 16832–16878 | 47 | — | &mut self | 1 | 3 | `right_pane_outline` | The outline of the active note, or the reason there is none. |
| 16880–16897 | 18 | — | &self | 0 | 0 | `centre_outline_row` | Put outline row `active` in the middle of the pane. |
| 16899–17015 | 117 | — | &mut self | 5 | 6 | `render_outline_pane` | — |
| 17017–17060 | 44 | — | &mut self | 2 | 1 | `sync_outline_list_rows` | Splice the outline list to the headings currently in the note. |
| 17062–17099 | 38 | — | &mut self | 1 | 1 | `activate_outline_heading` | Jump the editor to a heading. |
| 17101–17121 | 21 | — | &self | 1 | 1 | `render_right_pane_switcher` | The mode switcher at the bottom of the pane. |
| 17123–17151 | 29 | — | &self | 1 | 3 | `right_pane_mode_button` | — |
| 17153–17192 | 40 | — | &self | 2 | 3 | `status_right_pane_toggle` | The topbar toggle, placed to the right of the editor-fullscreen control. |
| 17194–17222 | 29 | — | &self | 2 | 3 | `sidebar_follow_button` | — |
| 17224–17253 | 30 | — | &self | 1 | 3 | `tree_sort_button` | — |
| 17255–17317 | 63 | — | &self | 3 | 5 | `collapse_tree_button` | The sidebar's expand/collapse-all control. |
| 17319–17341 | 23 | — | &self | 0 | 3 | `sidebar_settings_button` | The settings entry point that used to live in the sidebar footer. |
| 17343–17362 | 20 | — | &self | 0 | 1 | `rail_search_button` | The search mode's rail entry. |
| 17364–17385 | 22 | — | &self | 0 | 1 | `rail_open_vault_button` | The file-tree mode's rail entry. |
| 17387–17402 | 16 | — | &self | 0 | 1 | `rail_flat_files_button` | — |
| 17404–17455 | 52 | — | &self | 1 | 4 | `rail_plugin_button` | A plugin command's rail entry. |
| 17457–17503 | 47 | — | &self | 3 | 3 | `rail_plugin_overflow_button` | The rail's overflow control: the arrow that opens the popup holding the plugin modes that |
| 17505–17577 | 73 | — | &self | 4 | 2 | `render_activity_rail_plugin_overflow` | The popup behind the rail's overflow arrow. |
| 17579–17607 | 29 | — | &self | 0 | 3 | `new_note_button` | — |
| 17609–17637 | 29 | — | &self | 0 | 3 | `new_folder_button` | — |
| 17639–17698 | 60 | — | &self | 0 | 3 | `top_vault_selector` | The vault selector, at the left end of the top command bar. |
| 17700–17736 | 37 | — | &self | 2 | 3 | `status_sidebar_toggle` | The sidebar toggle, at the left end of the bottom bar. |
| 17738–17823 | 86 | — | &self | 7 | 4 | `render_search_correction_strip` | — |
| 17825–17861 | 37 | — | &self | 3 | 1 | `render_search_stats_strip` | — |
| 17863–17913 | 51 | — | &mut self | 3 | 2 | `prepare_search_result_rows` | Rebuild the prepared sidebar search rows when any of their inputs changed. |
| 17915–17942 | 28 | — | &mut self | 3 | 1 | `reveal_search_results_page_when_visible` | Reveal the next page of content hits when the last loaded row is already on screen. |
| 17944–17959 | 16 | — | &mut self | 2 | 2 | `sync_search_results_list` | Keep the virtual list's item count in step with the prepared rows. |
| 17961–17978 | 18 | — | &mut self | 2 | 1 | `reveal_selected_search_result` | Scroll the selected row into view. |
| 17980–17999 | 20 | — | &mut self | 2 | 1 | `activate_search_result_row` | Open the prepared sidebar search row the user activated. |
| 18001–18437 | 437 | — | &mut self | 11 | 8 | `render_global_search` | — |
| 18439–18597 | 159 | — | &mut self | 10 | 8 | `render_document_breadcrumbs` | The breadcrumb row. `Stateful` because the row owns the read-only double click: `.id()` is what |
| 18599–18728 | 130 | — | &mut self | 4 | 3 | `render_topbar` | — |
| 18730–18994 | 265 | — | &mut self | 12 | 10 | `render_tabbar` | The tab strip, which belongs to the editor column. |
| 18996–19028 | 33 | — | &self | 1 | 4 | `render_document_more_control` | — |
| 19030–19034 | 5 | — | &self | 0 | 0 | `editor_focus_mode_active` | — |
| 19036–19061 | 26 | — | &mut self | 1 | 1 | `sync_editor_focus_mode_panels` | Keep the transient panel composition coherent with the editor's fullscreen mode. |
| 19063–19101 | 39 | — | &mut self | 4 | 2 | `toggle_editor_focus_mode` | — |
| 19103–19122 | 20 | — | &self | 0 | 0 | `render_editor_page_controls` | The editor's page navigation: one chevron up, one chevron down. |
| 19124–19172 | 49 | — | &self | 5 | 8 | `page_control` | One half of the page pair. |
| 19174–19197 | 24 | — | &self | 1 | 3 | `render_editor_focus_control` | — |
| 19199–19227 | 29 | — | &self | 2 | 3 | `history_button` | — |
| 19229–19345 | 117 | — | &mut self | 15 | 8 | `sync_editor_list` | — |
| 19347–19415 | 69 | — | &mut self | 6 | 6 | `scroll_editor_to_top` | 1 await |
| 19417–19437 | 21 | — | &mut self | 2 | 1 | `finish_scroll_editor_to_top` | — |
| 19439–19468 | 30 | — | &mut self | 1 | 1 | `scroll_editor_to_bottom` | Jump the editor to the very bottom of the document — the `Shift` half of the page-down control. |
| 19470–19639 | 170 | — | &mut self | 16 | 6 | `prepare_editor_surface` | — |
| 19641–19732 | 92 | — | &mut self | 7 | 3 | `render_editor` | — |
| 19734–19791 | 58 | — | &mut self | 0 | 1 | `render_conflict_banner` | — |
| 19793–19807 | 15 | — | &self | 1 | 2 | `status_bar_inset` | The bottom inset a floating surface needs so it clears the bottom bar. |
| 19809–19941 | 133 | — | &mut self | 1 | 4 | `render_status` | The bottom bar: the sidebar toggle and the mode rail on the left, the file readouts and the |
| 19943–19987 | 45 | — | &self | 10 | 2 | `render_activity_rail` | The horizontal mode rail that sits at the left end of the bottom bar. |
| 19989–20042 | 54 | — | &self | 3 | 4 | `rail_button` | One control in the horizontal mode rail. |
| 20044–20117 | 74 | — | &self | 1 | 2 | `render_spotlight_row` | A palette row whose title is a file name, a folder name or a command title. |
| 20119–20214 | 96 | — | &self | 1 | 2 | `render_spotlight_content_row` | — |
| 20216–20224 | 9 | — | &self | 0 | 0 | `render_spotlight_section_header` | — |
| 20226–20708 | 483 | — | &mut self | 41 | 7 | `render_spotlight` | — |
| 20710–20792 | 83 | — | &self | 3 | 2 | `render_vault_switcher_search_field` | The vault switcher's name filter, rendered as the popup's header row. |
| 20794–20980 | 187 | — | &mut self | 12 | 5 | `render_vault_switcher` | — |
| 20982–20989 | 8 | — | &self | 4 | 1 | `font_family_for_target` | — |
| 20991–21009 | 19 | — | &mut self | 4 | 2 | `adjust_font_size` | — |
| 21011–21026 | 16 | — | &mut self | 4 | 1 | `set_font_family` | — |
| 21028–21038 | 11 | — | &mut self | 1 | 2 | `apply_editor_font_preset` | — |
| 21040–21080 | 41 | — | &self | 0 | 2 | `settings_font_button` | — |
| 21082–21222 | 141 | — | &mut self | 3 | 6 | `render_font_picker` | — |
| 21224–21248 | 25 | — | — | 0 | 1 | `settings_button` | — |
| 21250–21278 | 29 | — | &self | 2 | 2 | `settings_nav_item` | — |
| 21280–21312 | 33 | — | — | 0 | 0 | `settings_row` | — |
| 21314–22080 | 767 | — | &mut self | 19 | 5 | `render_settings_content` | — |
| 22082–22223 | 142 | — | &mut self | 1 | 1 | `render_settings_overlay` | — |

<a id="f0-at-22226"></a>

#### `impl Drop for WorkspaceWindow` — lines 22226–22255 · 30 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 22227–22254 | 28 | — | &mut self | 4 | 1 | `drop` | — |

<a id="f0-at-22257"></a>

#### `impl EntityInputHandler for WorkspaceWindow` — lines 22257–22772 · 516 lines · 8 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 22258–22308 | 51 | — | &mut self | 5 | 2 | `text_for_range` | — |
| 22310–22375 | 66 | — | &mut self | 6 | 2 | `selected_text_range` | — |
| 22377–22414 | 38 | — | &self | 5 | 2 | `marked_text_range` | — |
| 22416–22439 | 24 | — | &mut self | 4 | 1 | `unmark_text` | — |
| 22441–22512 | 72 | — | &mut self | 11 | 4 | `replace_text_in_range` | — |
| 22514–22608 | 95 | — | &mut self | 12 | 3 | `replace_and_mark_text_in_range` | — |
| 22610–22706 | 97 | — | &mut self | 3 | 4 | `bounds_for_range` | — |
| 22708–22771 | 64 | — | &mut self | 5 | 3 | `character_index_for_point` | — |

<a id="f0-at-22774"></a>

#### `impl Focusable for WorkspaceWindow` — lines 22774–22778 · 5 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 22775–22777 | 3 | — | &self | 0 | 0 | `focus_handle` | — |

<a id="f0-at-22786"></a>

#### `impl Render for EditorSurface` — lines 22786–23559 · 774 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 22787–23558 | 772 | — | &mut self | 31 | 7 | `render` | — |

<a id="f0-at-23561"></a>

#### `impl Render for WorkspaceWindow` — lines 23561–23818 · 258 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 23562–23817 | 256 | — | &mut self | 5 | 3 | `render` | — |

<a id="f0-traits"></a>

### Traits

_No trait definitions._

<a id="f0-fns"></a>

### Free functions

1 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 852–866 | 15 | — | 0 | 1 | `plugin_manifest_color` | — |

<a id="f0-types"></a>

### Types

| Lines | Len | Vis | Kind | Name | Members | Derives | Doc |
| --- | ---: | --- | --- | --- | ---: | --- | --- |
| 675–687 | 13 | — | struct | `FlatPreviewEntry` | 2 | — | One file's cached text preview for the two-line flat list. |
| 695–700 | 6 | — | enum | `RenameSurface` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 702–713 | 12 | — | struct | `RenameEdit` | 8 | Clone, Debug | — |
| 715–720 | 6 | — | struct | `ExpectedSelfRename` | 3 | Clone, Debug | — |
| 722–741 | 20 | — | struct | `PendingRenamePreview` | 4 | Clone, Debug | The name a rename keeps showing while its filesystem operation is in flight. |
| 743–754 | 12 | — | struct | `PendingGitRenameDecision` | 9 | Clone, Debug | — |
| 756–762 | 7 | — | struct | `GitRenameInFlight` | 4 | Clone, Debug | — |
| 767–771 | 5 | — | enum | `NavigationDisposition` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 773–784 | 12 | — | enum | `SettingsSection` | 9 | Clone, Copy, Debug, PartialEq, Eq | — |
| 830–836 | 7 | — | enum | `FontSettingTarget` | 4 | Clone, Copy, Debug, PartialEq, Eq | — |
| 868–880 | 13 | — | enum | `ScrollbarKind` | 5 | Clone, Copy, Debug, PartialEq, Eq | — |
| 882–886 | 5 | — | struct | `ScrollbarDrag` | 2 | Clone, Copy, Debug | — |
| 888–895 | 8 | — | struct | `MinimapPointerGesture` | 3 | Clone, Copy, Debug | — |
| 897–901 | 5 | — | enum | `SidebarFileView` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 903–908 | 6 | — | enum | `SidebarPanelMode` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 910–916 | 7 | — | struct | `TreeDragState` | 4 | Clone, Copy, Debug | — |
| 918–922 | 5 | — | enum | `ActivityRailSection` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 924–928 | 5 | — | struct | `ActivityRailItem` | 2 | Clone, Debug, PartialEq, Eq | — |
| 930–935 | 6 | — | struct | `ActivityRailDragState` | 3 | Clone, Debug | — |
| 937–951 | 15 | — | struct | `TabDragState` | 4 | Clone, Copy, Debug | A pointer gesture on the tab strip: which tab it started on, where, and whether it has mo… |
| 962–980 | 19 | — | enum | `FileOperationKind` | 4 | Clone, Debug | — |
| 1002–1006 | 5 | — | struct | `PendingFileOperation` | 2 | Clone, Debug | — |
| 1008–1012 | 5 | — | struct | `PendingVaultSwitch` | 3 | — | — |
| 1014–1019 | 6 | — | struct | `EditorShapedLineLayout` | 3 | Clone | — |
| 1021–1025 | 5 | — | enum | `EditorTextLayout` | 2 | Clone | — |
| 1285–1296 | 12 | — | struct | `EditorBlockLayout` | 5 | Clone | — |
| 1307–1322 | 16 | — | struct | `EditorPointerRowLayout` | 6 | Clone | — |
| 1324–1331 | 8 | — | struct | `EditorPointerCellLayout` | 3 | Clone | One cell of a rendered Markdown table row, as the pointer needs it: where the cell was pa… |
| 1333–1344 | 12 | — | struct | `EditorDragAutoscroll` | 3 | Clone, Copy, Debug | The edge-autoscroll that keeps a drag-selection growing while the pointer is held at (or… |
| 1346–1358 | 13 | — | struct | `PendingEditorBlockLayout` | 3 | Clone | — |
| 1372–1378 | 7 | — | struct | `PendingTransformPreview` | 2 | Clone, Debug | — |
| 1380–1384 | 5 | — | struct | `PluginCommandChoice` | 2 | Clone, Debug | — |
| 1386–1396 | 11 | — | struct | `PluginCommandPicker` | 4 | Clone, Debug | — |
| 1398–1404 | 7 | — | struct | `EditorFontMetricsCache` | 4 | Clone, Debug | — |
| 1406–1413 | 8 | — | struct | `EditorPreparedBlockKey` | 5 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 1415–1418 | 4 | — | struct | `EditorPreparedBlockCacheEntry` | 2 | — | — |
| 1420–1425 | 6 | — | struct | `EditorPreparedBlockCache` | 3 | Default | — |
| 1427–1431 | 5 | — | struct | `EditorShapedLineKey` | 2 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 1433–1436 | 4 | — | struct | `EditorShapedLineCacheEntry` | 2 | — | — |
| 1438–1443 | 6 | — | struct | `EditorShapedLineCache` | 3 | Default | — |
| 1445–1450 | 6 | — | struct | `EditorNumberShapeKey` | 3 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 1452–1455 | 4 | — | struct | `EditorNumberShapeCacheEntry` | 2 | — | — |
| 1457–1462 | 6 | — | struct | `EditorNumberShapeCache` | 3 | Default | — |
| 1464–1469 | 6 | — | struct | `EditorTableMetrics` | 2 | — | Measured pixel widths of one table's columns: the CSS *min-content* and *max-content* wid… |
| 1471–1475 | 5 | — | struct | `EditorTableMetricsEntry` | 3 | — | — |
| 1477–1487 | 11 | — | struct | `EditorTableMetricsCache` | 1 | Default | Caches [`EditorTableMetrics`] per table and per typography. |
| 1733–1740 | 8 | — | struct | `EditorTypographySignature` | 5 | Clone, Debug, PartialEq, Eq | — |
| 1742–1754 | 13 | — | struct | `EditorSurface` | 11 | — | — |
| 1850–1857 | 8 | — | struct | `TreeProjectionCache` | 6 | — | — |
| 1859–1864 | 6 | — | struct | `QueuedTtsRender` | 3 | Clone, Debug | — |
| 1866–1870 | 5 | — | struct | `PendingTtsConsent` | 2 | Clone | — |
| 1872–1879 | 8 | — | enum | `PendingTtsAction` | 2 | Clone | — |
| 1881–1887 | 7 | — | struct | `PendingReadAloudDocumentChange` | 4 | Clone, Copy, Debug | — |
| 1889–1923 | 35 | — | struct | `EditorScrollRequest` | 5 | Clone, Copy, Debug | A queued editor scroll: which source line to bring into view, and where in the viewport it |
| 1925–1942 | 18 | — | enum | `EditorPageTurn` | 3 | Clone, Copy, Debug, Default, PartialEq, Eq | Where a page turn is in its life. |
| 1944–1955 | 12 | — | struct | `CodeCopyConfirmation` | 3 | Clone, Copy, Debug, PartialEq, Eq | A code block whose copy control is showing its confirmation. |
| 1967–1982 | 16 | — | struct | `ReplaceUndoReveal` | 3 | Clone, Copy, Debug | Where a single find-bar replacement wrote, and the revision it produced. |
| 1988–2447 | 460 | pub | struct | `WorkspaceWindow` | 201 | — | — |
| 2449–2458 | 10 | — | enum | `LinkDestination` | 2 | — | What a link under the caret resolves to, decided while the document is still borrowed. |
| 23832–23837 | 6 | — | enum | `RenameWordClass` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 23848–23860 | 13 | — | struct | `EditorScrollbarFrameUnits` | 4 | Clone, Copy, Debug | One frame of editor scrollbar and minimap-viewport geometry, resolved from a single autho… |
| 23862–23884 | 23 | — | enum | `EditorPositionAuthority` | 2 | Clone, Copy, Debug, PartialEq, Eq | Which source names the viewport's **top** this frame. |

<a id="f0-members"></a>

### Struct fields and enum variants

Every field and variant, in file order. A struct whose fields are only used together is
a candidate to move out whole; a struct read field-by-field across the file is the one
that keeps everything coupled.

| Owner | Kind | Name | Type | Line | Vis | Doc |
| --- | --- | --- | --- | ---: | --- | --- |
| `FlatPreviewEntry` struct | field | `modified` | `Option<SystemTime>` | 683 | — | — |
| `FlatPreviewEntry` struct | field | `preview` | `Option<SharedString>` | 684 | — | The single-line preview, or `None` when the file could not be read at all. A failure is c… |
| `RenameSurface` enum | variant | `Tree` | — | 697 | — | — |
| `RenameSurface` enum | variant | `Flat` | — | 698 | — | — |
| `RenameSurface` enum | variant | `Header` | — | 699 | — | — |
| `RenameEdit` struct | field | `file_id` | `FileId` | 704 | — | — |
| `RenameEdit` struct | field | `relative_path` | `inkvault_core::VaultRelativePath` | 705 | — | — |
| `RenameEdit` struct | field | `original_value` | `String` | 706 | — | — |
| `RenameEdit` struct | field | `value` | `String` | 707 | — | — |
| `RenameEdit` struct | field | `cursor` | `usize` | 708 | — | — |
| `RenameEdit` struct | field | `selection_anchor` | `Option<usize>` | 709 | — | — |
| `RenameEdit` struct | field | `surface` | `RenameSurface` | 710 | — | — |
| `RenameEdit` struct | field | `focus_editor_after_commit` | `bool` | 711 | — | Header-only Tab intent: commit the normalized rename, then place the caret at source star… |
| `ExpectedSelfRename` struct | field | `from` | `VaultRelativePath` | 717 | — | — |
| `ExpectedSelfRename` struct | field | `to` | `VaultRelativePath` | 718 | — | — |
| `ExpectedSelfRename` struct | field | `allow_reverse` | `bool` | 719 | — | — |
| `PendingRenamePreview` struct | field | `file_id` | `FileId` | 734 | — | — |
| `PendingRenamePreview` struct | field | `to` | `VaultRelativePath` | 735 | — | The destination path; the preview retires once the tree carries this. |
| `PendingRenamePreview` struct | field | `label` | `String` | 737 | — | The sidebar label. A file keeps its extension, a folder is the new name verbatim. |
| `PendingRenamePreview` struct | field | `stem` | `String` | 739 | — | The stem the editor's virtual title draws. |
| `PendingGitRenameDecision` struct | field | `generation` | `u64` | 745 | — | — |
| `PendingGitRenameDecision` struct | field | `file_id` | `FileId` | 746 | — | — |
| `PendingGitRenameDecision` struct | field | `surface` | `RenameSurface` | 747 | — | — |
| `PendingGitRenameDecision` struct | field | `original_value` | `String` | 748 | — | — |
| `PendingGitRenameDecision` struct | field | `from` | `VaultRelativePath` | 749 | — | — |
| `PendingGitRenameDecision` struct | field | `to` | `VaultRelativePath` | 750 | — | — |
| `PendingGitRenameDecision` struct | field | `new_stem` | `String` | 751 | — | — |
| `PendingGitRenameDecision` struct | field | `checking` | `bool` | 752 | — | — |
| `PendingGitRenameDecision` struct | field | `focus_editor_after_commit` | `bool` | 753 | — | — |
| `GitRenameInFlight` struct | field | `generation` | `u64` | 758 | — | — |
| `GitRenameInFlight` struct | field | `from` | `VaultRelativePath` | 759 | — | — |
| `GitRenameInFlight` struct | field | `to` | `VaultRelativePath` | 760 | — | — |
| `GitRenameInFlight` struct | field | `baseline` | `VaultTreeSnapshot` | 761 | — | — |
| `NavigationDisposition` enum | variant | `CurrentTab` | — | 769 | — | — |
| `NavigationDisposition` enum | variant | `NewTab` | — | 770 | — | — |
| `SettingsSection` enum | variant | `General` | — | 775 | — | — |
| `SettingsSection` enum | variant | `Appearance` | — | 776 | — | — |
| `SettingsSection` enum | variant | `Interface` | — | 777 | — | — |
| `SettingsSection` enum | variant | `Editor` | — | 778 | — | — |
| `SettingsSection` enum | variant | `FilesAndLinks` | — | 779 | — | — |
| `SettingsSection` enum | variant | `UserDictionary` | — | 780 | — | — |
| `SettingsSection` enum | variant | `Hotkeys` | — | 781 | — | — |
| `SettingsSection` enum | variant | `CorePlugins` | — | 782 | — | — |
| `SettingsSection` enum | variant | `CommunityPlugins` | — | 783 | — | — |
| `FontSettingTarget` enum | variant | `Interface` | — | 832 | — | — |
| `FontSettingTarget` enum | variant | `Tree` | — | 833 | — | — |
| `FontSettingTarget` enum | variant | `Editor` | — | 834 | — | — |
| `FontSettingTarget` enum | variant | `Code` | — | 835 | — | — |
| `ScrollbarKind` enum | variant | `Tree` | — | 870 | — | — |
| `ScrollbarKind` enum | variant | `Editor` | — | 871 | — | — |
| `ScrollbarKind` enum | variant | `GitHistory` | — | 872 | — | — |
| `ScrollbarKind` enum | variant | `RightPane` | — | 873 | — | The right pane's outline list. A separate kind rather than a reuse of `Tree` because the… |
| `ScrollbarKind` enum | variant | `GitChanges` | — | 876 | — | The git source-control panel's changed-files list (iteration 73, item 9). Every one of its |
| `ScrollbarDrag` struct | field | `kind` | `ScrollbarKind` | 884 | — | — |
| `ScrollbarDrag` struct | field | `pointer_delta` | `f32` | 885 | — | — |
| `MinimapPointerGesture` struct | field | `press_y` | `f32` | 890 | — | — |
| `MinimapPointerGesture` struct | field | `grab_offset_fraction` | `f32` | 891 | — | Where in the band the reader took hold, as a panel fraction. The drag keeps that point un… |
| `MinimapPointerGesture` struct | field | `dragging` | `bool` | 894 | — | — |
| `SidebarFileView` enum | variant | `Tree` | — | 899 | — | — |
| `SidebarFileView` enum | variant | `Flat` | — | 900 | — | — |
| `SidebarPanelMode` enum | variant | `Tree` | — | 905 | — | — |
| `SidebarPanelMode` enum | variant | `FlatFiles` | — | 906 | — | — |
| `SidebarPanelMode` enum | variant | `GitChanges` | — | 907 | — | — |
| `TreeDragState` struct | field | `file_id` | `FileId` | 912 | — | — |
| `TreeDragState` struct | field | `origin` | `Point<Pixels>` | 913 | — | — |
| `TreeDragState` struct | field | `dragging` | `bool` | 914 | — | — |
| `TreeDragState` struct | field | `view` | `SidebarFileView` | 915 | — | — |
| `ActivityRailSection` enum | variant | `System` | — | 920 | — | — |
| `ActivityRailSection` enum | variant | `Community` | — | 921 | — | — |
| `ActivityRailItem` struct | field | `section` | `ActivityRailSection` | 926 | — | — |
| `ActivityRailItem` struct | field | `key` | `String` | 927 | — | — |
| `ActivityRailDragState` struct | field | `item` | `ActivityRailItem` | 932 | — | — |
| `ActivityRailDragState` struct | field | `origin` | `Point<Pixels>` | 933 | — | — |
| `ActivityRailDragState` struct | field | `dragging` | `bool` | 934 | — | — |
| `TabDragState` struct | field | `tab_id` | `TabId` | 946 | — | — |
| `TabDragState` struct | field | `origin` | `Point<Pixels>` | 947 | — | — |
| `TabDragState` struct | field | `dragging` | `bool` | 948 | — | — |
| `TabDragState` struct | field | `hover` | `Option<TabId>` | 949 | — | The tab the pointer is over while dragging, which is the one gap the insertion line names. |
| `FileOperationKind` enum | variant | `Rename` | `{ from: VaultRelativePath, new_stem: String }` | 964 | — | — |
| `FileOperationKind` enum | variant | `GitRename` | `{ from: VaultRelativePath, to: VaultRelativePath }` | 968 | — | — |
| `FileOperationKind` enum | variant | `Move` | `{ from: VaultRelativePath, destination: Option<VaultRelativePath> }` | 972 | — | — |
| `FileOperationKind` enum | variant | `Trash` | `{ from: VaultRelativePath, affected_files: Vec<FileId> }` | 976 | — | — |
| `PendingFileOperation` struct | field | `kind` | `FileOperationKind` | 1004 | — | — |
| `PendingFileOperation` struct | field | `waiting_for_save` | `HashSet<DocumentId>` | 1005 | — | — |
| `PendingVaultSwitch` struct | field | `path` | `std::path::PathBuf` | 1009 | — | — |
| `PendingVaultSwitch` struct | field | `window` | `AnyWindowHandle` | 1010 | — | — |
| `PendingVaultSwitch` struct | field | `waiting_for_save` | `HashSet<DocumentId>` | 1011 | — | — |
| `EditorShapedLineLayout` struct | field | `line` | `Arc<ShapedLine>` | 1016 | — | — |
| `EditorShapedLineLayout` struct | field | `bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 1017 | — | — |
| `EditorShapedLineLayout` struct | field | `line_height` | `Pixels` | 1018 | — | — |
| `EditorTextLayout` enum | variant | `Rich` | `(TextLayout)` | 1023 | — | — |
| `EditorTextLayout` enum | variant | `Shaped` | `(EditorShapedLineLayout)` | 1024 | — | — |
| `EditorBlockLayout` struct | field | `map` | `Arc<DisplayMap>` | 1287 | — | Keep the immutable display-map owner instead of cloning a `VisualBlock` (and all of its |
| `EditorBlockLayout` struct | field | `block_index` | `usize` | 1290 | — | — |
| `EditorBlockLayout` struct | field | `line_index` | `usize` | 1291 | — | — |
| `EditorBlockLayout` struct | field | `layout` | `EditorTextLayout` | 1292 | — | — |
| `EditorBlockLayout` struct | field | `visible_offset` | `usize` | 1293 | — | Byte offset in the block's visible text where this shaped layout begins. Hanging-list |
| `EditorPointerRowLayout` struct | field | `bounds` | `Bounds<Pixels>` | 1309 | — | — |
| `EditorPointerRowLayout` struct | field | `block_index` | `usize` | 1310 | — | — |
| `EditorPointerRowLayout` struct | field | `line_index` | `usize` | 1311 | — | — |
| `EditorPointerRowLayout` struct | field | `layout` | `Option<EditorTextLayout>` | 1312 | — | — |
| `EditorPointerRowLayout` struct | field | `visible_offset` | `usize` | 1313 | — | — |
| `EditorPointerRowLayout` struct | field | `cells` | `Rc<RefCell<Vec<EditorPointerCellLayout>>>` | 1314 | — | One entry per cell of a rendered Markdown table row, in column order; empty otherwise. |
| `EditorPointerCellLayout` struct | field | `bounds` | `Bounds<Pixels>` | 1328 | — | — |
| `EditorPointerCellLayout` struct | field | `layout` | `EditorTextLayout` | 1329 | — | — |
| `EditorPointerCellLayout` struct | field | `visible_offset` | `usize` | 1330 | — | — |
| `EditorDragAutoscroll` struct | field | `velocity` | `f32` | 1337 | — | Signed pixels per tick; positive scrolls the document forward (the viewport moves down). |
| `EditorDragAutoscroll` struct | field | `pointer` | `Point<Pixels>` | 1339 | — | The pointer position the selection keeps being extended to. The pointer does not have to… |
| `EditorDragAutoscroll` struct | field | `generation` | `u64` | 1342 | — | Identifies the owning gesture; a newer gesture retires an older task. |
| `PendingEditorBlockLayout` struct | field | `layout` | `Option<EditorTextLayout>` | 1348 | — | The row's own text layout, when the row is one run of text. `None` for a rendered Markdown |
| `PendingEditorBlockLayout` struct | field | `visible_offset` | `usize` | 1351 | — | — |
| `PendingEditorBlockLayout` struct | field | `cells` | `Rc<RefCell<Vec<EditorPointerCellLayout>>>` | 1352 | — | One entry per cell of a rendered Markdown table row; empty for every other row. |
| `PendingTransformPreview` struct | field | `plan` | `TransformPlan` | 1374 | — | — |
| `PendingTransformPreview` struct | field | `rows` | `Arc<[crate::plugins::transform::TransformPreviewRow]>` | 1375 | — | Aligned side-by-side rows. One row is one *change*, so a deleted line carries a `None` af… |
| `PluginCommandChoice` struct | field | `id` | `String` | 1382 | — | — |
| `PluginCommandChoice` struct | field | `title` | `String` | 1383 | — | — |
| `PluginCommandPicker` struct | field | `plugin_id` | `String` | 1388 | — | — |
| `PluginCommandPicker` struct | field | `plugin_name` | `String` | 1389 | — | — |
| `PluginCommandPicker` struct | field | `target_file_name` | `Option<String>` | 1390 | — | Full file name of the document the chosen command will transform. |
| `PluginCommandPicker` struct | field | `commands` | `Vec<PluginCommandChoice>` | 1395 | — | — |
| `EditorFontMetricsCache` struct | field | `family` | `String` | 1400 | — | — |
| `EditorFontMetricsCache` struct | field | `pixel_size` | `f32` | 1401 | — | — |
| `EditorFontMetricsCache` struct | field | `ch_advance` | `f32` | 1402 | — | — |
| `EditorFontMetricsCache` struct | field | `space_advance` | `f32` | 1403 | — | — |
| `EditorPreparedBlockKey` struct | field | `document_id` | `DocumentId` | 1408 | — | — |
| `EditorPreparedBlockKey` struct | field | `revision` | `Revision` | 1409 | — | — |
| `EditorPreparedBlockKey` struct | field | `projection_generation` | `u64` | 1410 | — | — |
| `EditorPreparedBlockKey` struct | field | `block_index` | `usize` | 1411 | — | — |
| `EditorPreparedBlockKey` struct | field | `theme_generation` | `u64` | 1412 | — | — |
| `EditorPreparedBlockCacheEntry` struct | field | `prepared` | `Arc<editor_block::PreparedBlock>` | 1416 | — | — |
| `EditorPreparedBlockCacheEntry` struct | field | `stamp` | `u64` | 1417 | — | — |
| `EditorPreparedBlockCache` struct | field | `entries` | `HashMap<EditorPreparedBlockKey, EditorPreparedBlockCacheEntry>` | 1422 | — | — |
| `EditorPreparedBlockCache` struct | field | `lru` | `VecDeque<(EditorPreparedBlockKey, u64)>` | 1423 | — | — |
| `EditorPreparedBlockCache` struct | field | `clock` | `u64` | 1424 | — | — |
| `EditorShapedLineKey` struct | field | `prepared` | `EditorPreparedBlockKey` | 1429 | — | — |
| `EditorShapedLineKey` struct | field | `typography_generation` | `u64` | 1430 | — | — |
| `EditorShapedLineCacheEntry` struct | field | `line` | `Arc<ShapedLine>` | 1434 | — | — |
| `EditorShapedLineCacheEntry` struct | field | `stamp` | `u64` | 1435 | — | — |
| `EditorShapedLineCache` struct | field | `entries` | `HashMap<EditorShapedLineKey, EditorShapedLineCacheEntry>` | 1440 | — | — |
| `EditorShapedLineCache` struct | field | `lru` | `VecDeque<(EditorShapedLineKey, u64)>` | 1441 | — | — |
| `EditorShapedLineCache` struct | field | `clock` | `u64` | 1442 | — | — |
| `EditorNumberShapeKey` struct | field | `value` | `usize` | 1447 | — | — |
| `EditorNumberShapeKey` struct | field | `typography_generation` | `u64` | 1448 | — | — |
| `EditorNumberShapeKey` struct | field | `theme_generation` | `u64` | 1449 | — | — |
| `EditorNumberShapeCacheEntry` struct | field | `line` | `Arc<ShapedLine>` | 1453 | — | — |
| `EditorNumberShapeCacheEntry` struct | field | `stamp` | `u64` | 1454 | — | — |
| `EditorNumberShapeCache` struct | field | `entries` | `HashMap<EditorNumberShapeKey, EditorNumberShapeCacheEntry>` | 1459 | — | — |
| `EditorNumberShapeCache` struct | field | `lru` | `VecDeque<(EditorNumberShapeKey, u64)>` | 1460 | — | — |
| `EditorNumberShapeCache` struct | field | `clock` | `u64` | 1461 | — | — |
| `EditorTableMetrics` struct | field | `min` | `Vec<f32>` | 1467 | — | — |
| `EditorTableMetrics` struct | field | `max` | `Vec<f32>` | 1468 | — | — |
| `EditorTableMetricsEntry` struct | field | `columns` | `Arc<MarkdownTableColumns>` | 1472 | — | — |
| `EditorTableMetricsEntry` struct | field | `typography_generation` | `u64` | 1473 | — | — |
| `EditorTableMetricsEntry` struct | field | `metrics` | `Arc<EditorTableMetrics>` | 1474 | — | — |
| `EditorTableMetricsCache` struct | field | `entries` | `Vec<EditorTableMetricsEntry>` | 1486 | — | — |
| `EditorTypographySignature` struct | field | `editor_font_family` | `String` | 1735 | — | — |
| `EditorTypographySignature` struct | field | `code_font_family` | `String` | 1736 | — | — |
| `EditorTypographySignature` struct | field | `font_size_bits` | `u32` | 1737 | — | — |
| `EditorTypographySignature` struct | field | `ui_zoom_bits` | `u32` | 1738 | — | — |
| `EditorTypographySignature` struct | field | `reading_mode` | `bool` | 1739 | — | — |
| `EditorSurface` struct | field | `workspace` | `WeakEntity<WorkspaceWindow>` | 1743 | — | — |
| `EditorSurface` struct | field | `font_metrics_cache` | `Option<EditorFontMetricsCache>` | 1744 | — | — |
| `EditorSurface` struct | field | `prepared_blocks` | `Rc<RefCell<EditorPreparedBlockCache>>` | 1745 | — | — |
| `EditorSurface` struct | field | `shaped_lines` | `Rc<RefCell<EditorShapedLineCache>>` | 1746 | — | — |
| `EditorSurface` struct | field | `number_lines` | `Rc<RefCell<EditorNumberShapeCache>>` | 1747 | — | — |
| `EditorSurface` struct | field | `table_metrics` | `Rc<RefCell<EditorTableMetricsCache>>` | 1748 | — | — |
| `EditorSurface` struct | field | `viewport_scene` | `crate::ui::editor_viewport_paint::ViewportScene` | 1749 | — | — |
| `EditorSurface` struct | field | `last_projection` | `Option<Arc<DisplayMap>>` | 1750 | — | — |
| `EditorSurface` struct | field | `projection_generation` | `u64` | 1751 | — | — |
| `EditorSurface` struct | field | `typography_signature` | `Option<EditorTypographySignature>` | 1752 | — | — |
| `EditorSurface` struct | field | `typography_generation` | `u64` | 1753 | — | — |
| `TreeProjectionCache` struct | field | `tree_version` | `u64` | 1851 | — | — |
| `TreeProjectionCache` struct | field | `tree_nodes` | `Arc<[inkvault_core::vault::VaultNode]>` | 1852 | — | — |
| `TreeProjectionCache` struct | field | `sort_mode` | `TreeSortMode` | 1853 | — | — |
| `TreeProjectionCache` struct | field | `expanded_epoch` | `u64` | 1854 | — | — |
| `TreeProjectionCache` struct | field | `manual_epoch` | `u64` | 1855 | — | — |
| `TreeProjectionCache` struct | field | `rows` | `Arc<[VisibleTreeRow]>` | 1856 | — | — |
| `QueuedTtsRender` struct | field | `file_name` | `String` | 1861 | — | — |
| `QueuedTtsRender` struct | field | `total` | `usize` | 1862 | — | — |
| `QueuedTtsRender` struct | field | `request` | `RecordingRequest` | 1863 | — | — |
| `PendingTtsConsent` struct | field | `backend` | `PluginTtsBackend` | 1868 | — | — |
| `PendingTtsConsent` struct | field | `action` | `PendingTtsAction` | 1869 | — | — |
| `PendingTtsAction` enum | variant | `Playback` | `(inkvault_core::speech::SpeechPlan)` | 1874 | — | — |
| `PendingTtsAction` enum | variant | `Recording` | `{ plan: inkvault_core::speech::SpeechPlan, file_name: String }` | 1875 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `document_id` | `DocumentId` | 1883 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `observed_revision` | `Revision` | 1884 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `resume_source` | `SourceOffset` | 1885 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `resume_after_keep` | `bool` | 1886 | — | — |
| `EditorScrollRequest` struct | field | `source_line` | `usize` | 1897 | — | — |
| `EditorScrollRequest` struct | field | `centred` | `bool` | 1898 | — | Land the line in the middle of the viewport instead of against its top edge. A find hit r… |
| `EditorScrollRequest` struct | field | `centre_offset` | `Option<usize>` | 1902 | — | The source byte whose **visual row** has to end up centred, for a centred request that is… |
| `EditorScrollRequest` struct | field | `landing` | `Option<ListOffset>` | 1907 | — | Land *exactly* here on the final frame, instead of on the line the interpolation ends at. |
| `EditorScrollRequest` struct | field | `path` | `Option<EditorPagePath>` | 1914 | — | The straight pixel line a page turn travels, when the turn has one to travel. |
| `EditorPageTurn` enum | variant | `Idle` | — | 1935 | — | No page turn in flight. |
| `EditorPageTurn` enum | variant | `Travelling` | — | 1938 | — | The tween is running. |
| `EditorPageTurn` enum | variant | `Landed` | — | 1940 | — | The tween has landed and the history has not been settled against the real position yet. |
| `CodeCopyConfirmation` struct | field | `document_id` | `DocumentId` | 1952 | — | — |
| `CodeCopyConfirmation` struct | field | `block_index` | `usize` | 1953 | — | — |
| `CodeCopyConfirmation` struct | field | `token` | `u64` | 1954 | — | — |
| `ReplaceUndoReveal` struct | field | `document_id` | `DocumentId` | 1979 | — | — |
| `ReplaceUndoReveal` struct | field | `revision` | `Revision` | 1980 | — | — |
| `ReplaceUndoReveal` struct | field | `offset` | `SourceOffset` | 1981 | — | — |
| `WorkspaceWindow` struct | field | `app` | `AppModel` | 1989 | — | — |
| `WorkspaceWindow` struct | field | `vault` | `VaultModel` | 1990 | — | — |
| `WorkspaceWindow` struct | field | `vault_metadata` | `VaultMetadata` | 1991 | — | — |
| `WorkspaceWindow` struct | field | `editor` | `EditorViewState` | 1992 | — | — |
| `WorkspaceWindow` struct | field | `search` | `SearchState` | 1993 | — | — |
| `WorkspaceWindow` struct | field | `find` | `FindState` | 1994 | — | — |
| `WorkspaceWindow` struct | field | `find_worker` | `FindWorker` | 1995 | — | — |
| `WorkspaceWindow` struct | field | `events_tx` | `Sender<AppEvent>` | 1996 | — | — |
| `WorkspaceWindow` struct | field | `events_rx` | `Receiver<AppEvent>` | 1997 | — | — |
| `WorkspaceWindow` struct | field | `index_writer` | `IndexWriter` | 1998 | — | — |
| `WorkspaceWindow` struct | field | `search_worker` | `SearchWorker` | 1999 | — | — |
| `WorkspaceWindow` struct | field | `search_highlight_worker` | `SearchHighlightWorker` | 2000 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_worker` | `SpellcheckWorker` | 2001 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_requested` | `Option<(DocumentId, Revision)>` | 2002 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_document` | `Option<DocumentId>` | 2003 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_revision` | `Option<Revision>` | 2004 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_ranges` | `Arc<[Range<SourceOffset>]>` | 2005 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_claimed_words` | `Arc<BTreeSet<String>>` | 2006 | — | The words the reader has claimed — the user dictionary, held here so every pass can be as… |
| `WorkspaceWindow` struct | field | `spellcheck_suggestions` | `HashMap<String, Arc<[String]>>` | 2013 | — | The corrections for the words the last completed spell-check pass flagged, keyed by the w… |
| `WorkspaceWindow` struct | field | `spellcheck_last_error` | `Option<String>` | 2028 | — | — |
| `WorkspaceWindow` struct | field | `spelling` | `SpellingState` | 2029 | — | Foreground state of the correction popup: what is applied, what is in flight, and what the |
| `WorkspaceWindow` struct | field | `spelling_worker` | `SpellingWorker` | 2033 | — | The `inkvault-spelling` thread. One per window, created once (handbook §9.7). |
| `WorkspaceWindow` struct | field | `spelling_exclusions` | `Option<CachedExclusions>` | 2035 | — | The active document's non-prose ranges, for the one revision they were computed from |
| `WorkspaceWindow` struct | field | `index_path` | `PathBuf` | 2038 | — | The search index this workspace's frequencies are read from. Kept because the spelling |
| `WorkspaceWindow` struct | field | `save_worker` | `SaveWorker` | 2041 | — | — |
| `WorkspaceWindow` struct | field | `git_worker` | `GitWorker` | 2042 | — | — |
| `WorkspaceWindow` struct | field | `git` | `GitUiState` | 2043 | — | — |
| `WorkspaceWindow` struct | field | `minimap_worker` | `MinimapWorker` | 2044 | — | — |
| `WorkspaceWindow` struct | field | `inline_image_worker` | `InlineImageWorker` | 2045 | — | — |
| `WorkspaceWindow` struct | field | `inline_image_cache` | `Rc<RefCell<InlineImageCache>>` | 2046 | — | — |
| `WorkspaceWindow` struct | field | `plugin_catalog` | `PluginCatalog` | 2047 | — | — |
| `WorkspaceWindow` struct | field | `plugin_worker` | `PluginWorker` | 2048 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud` | `ReadAloudState` | 2049 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_worker` | `ReadAloudWorker` | 2050 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recorder` | `ReadAloudRecorder` | 2051 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recording` | `RecordingState` | 2052 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recording_name` | `Option<String>` | 2053 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_render_queue` | `VecDeque<QueuedTtsRender>` | 2054 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_backend` | `SpeechBackend` | 2055 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_panel_open` | `bool` | 2056 | — | Central floating Read Aloud launch/control palette opened from the activity rail. |
| `WorkspaceWindow` struct | field | `read_aloud_panel_was_open` | `bool` | 2058 | — | Remembered Read Aloud palette visibility across an editor-fullscreen period. Focus mode is |
| `WorkspaceWindow` struct | field | `read_aloud_follow_caret` | `Option<SourceOffset>` | 2063 | — | The caret offset Read Aloud follow last placed, while it owns the caret. The pump compares |
| `WorkspaceWindow` struct | field | `read_aloud_chunk_started_at` | `Option<Instant>` | 2066 | — | When the currently audible chunk started, and which chunk it was. Together with the chunk… |
| `WorkspaceWindow` struct | field | `read_aloud_started_index` | `Option<usize>` | 2075 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_chunk_elapsed` | `Duration` | 2076 | — | Audible time already accumulated inside the current chunk, i.e. the position the audio wi… |
| `WorkspaceWindow` struct | field | `read_aloud_pause_started_at` | `Option<Instant>` | 2079 | — | `Some` exactly while the session is paused, so the running anchor is known to be stopped. |
| `WorkspaceWindow` struct | field | `read_aloud_offset` | `Option<(DocumentId, Revision, SourceOffset)>` | 2081 | — | Cached estimate of the source offset Read Aloud is speaking right now, with the document… |
| `WorkspaceWindow` struct | field | `read_aloud_settings_open` | `bool` | 2089 | — | Detailed provider/chunk/buffer settings shown in the ordinary left sidebar. |
| `WorkspaceWindow` struct | field | `sidebar_panel_mode` | `SidebarPanelMode` | 2091 | — | — |
| `WorkspaceWindow` struct | field | `pending_tts_consent` | `Option<PendingTtsConsent>` | 2092 | — | — |
| `WorkspaceWindow` struct | field | `pending_read_aloud_document_change` | `Option<PendingReadAloudDocumentChange>` | 2093 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_accepted_stale_revision` | `Option<(DocumentId, Revision)>` | 2094 | — | — |
| `WorkspaceWindow` struct | field | `plugin_request_generation` | `u64` | 2095 | — | — |
| `WorkspaceWindow` struct | field | `plugin_in_flight` | `Option<u64>` | 2096 | — | — |
| `WorkspaceWindow` struct | field | `plugin_preview_build_in_flight` | `Option<u64>` | 2097 | — | — |
| `WorkspaceWindow` struct | field | `plugin_fault_counts` | `HashMap<String, u8>` | 2098 | — | — |
| `WorkspaceWindow` struct | field | `plugin_session_blocked` | `HashSet<String>` | 2099 | — | — |
| `WorkspaceWindow` struct | field | `plugin_command_picker` | `Option<PluginCommandPicker>` | 2100 | — | — |
| `WorkspaceWindow` struct | field | `pending_transform_preview` | `Option<PendingTransformPreview>` | 2101 | — | — |
| `WorkspaceWindow` struct | field | `transform_diff_list` | `ListState` | 2102 | — | — |
| `WorkspaceWindow` struct | field | `minimap_generation` | `u64` | 2103 | — | — |
| `WorkspaceWindow` struct | field | `minimap_observed_signature` | `Option<(DocumentId, Revision, usize)>` | 2104 | — | — |
| `WorkspaceWindow` struct | field | `minimap_dispatched_signature` | `Option<(DocumentId, Revision, usize)>` | 2105 | — | — |
| `WorkspaceWindow` struct | field | `minimap_dispatch_due` | `Option<Instant>` | 2106 | — | — |
| `WorkspaceWindow` struct | field | `minimap_snapshot` | `Option<Arc<MinimapSnapshot>>` | 2107 | — | — |
| `WorkspaceWindow` struct | field | `minimap_texture_cache` | `Rc<RefCell<crate::ui::minimap::MinimapTextureCache>>` | 2108 | — | — |
| `WorkspaceWindow` struct | field | `minimap_interaction_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2109 | — | Exact painted hit surface. Minimap gestures must not borrow editor-list bounds because the |
| `WorkspaceWindow` struct | field | `inline_title_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2112 | — | Exact painted width of the virtual filename row. The inline title reuses the file-tree |
| `WorkspaceWindow` struct | field | `rename_lane_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2118 | — | Exact painted width of the rename lane in whichever file list is on screen. |
| `WorkspaceWindow` struct | field | `minimap_pointer_gesture` | `Option<MinimapPointerGesture>` | 2127 | — | — |
| `WorkspaceWindow` struct | field | `minimap_scroll_generation` | `u64` | 2128 | — | — |
| `WorkspaceWindow` struct | field | `font_catalog` | `FontCatalogWorker` | 2129 | — | — |
| `WorkspaceWindow` struct | field | `font_catalog_loading` | `bool` | 2130 | — | — |
| `WorkspaceWindow` struct | field | `focus_handle` | `FocusHandle` | 2131 | — | — |
| `WorkspaceWindow` struct | field | `tree_list` | `ListState` | 2132 | — | — |
| `WorkspaceWindow` struct | field | `tree_list_ids` | `Vec<FileId>` | 2133 | — | — |
| `WorkspaceWindow` struct | field | `tree_projection_cache` | `Option<TreeProjectionCache>` | 2134 | — | — |
| `WorkspaceWindow` struct | field | `tree_expanded_epoch` | `u64` | 2135 | — | — |
| `WorkspaceWindow` struct | field | `tree_manual_epoch` | `u64` | 2136 | — | — |
| `WorkspaceWindow` struct | field | `flat_manual_epoch` | `u64` | 2137 | — | — |
| `WorkspaceWindow` struct | field | `flat_list` | `ListState` | 2138 | — | — |
| `WorkspaceWindow` struct | field | `flat_list_ids` | `Vec<FileId>` | 2139 | — | — |
| `WorkspaceWindow` struct | field | `flat_preview_cache` | `Rc<RefCell<HashMap<VaultRelativePath, FlatPreviewEntry>>>` | 2140 | — | Cached one-line text previews for the two-line flat list, keyed by relative path. |
| `WorkspaceWindow` struct | field | `flat_preview_in_flight` | `HashSet<VaultRelativePath>` | 2147 | — | The paths whose preview read is currently in flight. |
| `WorkspaceWindow` struct | field | `search_results_list` | `ListState` | 2154 | — | Virtual list backing the sidebar search results. A 500-hit search must not materialize 500 |
| `WorkspaceWindow` struct | field | `search_results_revealed` | `Option<(u64, usize)>` | 2158 | — | The `(result epoch, search.selected)` pair the results list was last scrolled for. Keying… |
| `WorkspaceWindow` struct | field | `pending_sidebar_reveal` | `Option<FileId>` | 2162 | — | — |
| `WorkspaceWindow` struct | field | `pending_sidebar_reveal_center` | `bool` | 2163 | — | — |
| `WorkspaceWindow` struct | field | `deferred_session_dirty` | `bool` | 2164 | — | A session capture+persist a sidebar scroll handler asked for but may not perform itself. |
| `WorkspaceWindow` struct | field | `pending_replace_undo_reveal` | `Option<ReplaceUndoReveal>` | 2172 | — | Where a single find-bar replacement wrote; consumed by the next Undo (see [`ReplaceUndoRe… |
| `WorkspaceWindow` struct | field | `pending_tree_scroll_restore` | `Option<VaultRelativePath>` | 2174 | — | — |
| `WorkspaceWindow` struct | field | `pending_flat_scroll_restore` | `Option<VaultRelativePath>` | 2175 | — | — |
| `WorkspaceWindow` struct | field | `last_sidebar_view_state_capture` | `Option<Instant>` | 2176 | — | — |
| `WorkspaceWindow` struct | field | `index_health_in_flight` | `bool` | 2177 | — | — |
| `WorkspaceWindow` struct | field | `index_health_due` | `Option<Instant>` | 2178 | — | — |
| `WorkspaceWindow` struct | field | `tree_drag` | `Option<TreeDragState>` | 2179 | — | — |
| `WorkspaceWindow` struct | field | `activity_rail_drag` | `Option<ActivityRailDragState>` | 2180 | — | — |
| `WorkspaceWindow` struct | field | `tab_drag` | `Option<TabDragState>` | 2181 | — | The tab strip's own reorder gesture (iteration 73, item 8). |
| `WorkspaceWindow` struct | field | `git_hovered_row` | `Option<usize>` | 2183 | — | Which Git changes row the pointer is over (iteration 73, item 9). The row's `+`, `−` and |
| `WorkspaceWindow` struct | field | `editor_surface` | `Entity<EditorSurface>` | 2192 | — | — |
| `WorkspaceWindow` struct | field | `editor_list` | `ListState` | 2193 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_document` | `Option<DocumentId>` | 2194 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_revision` | `Option<Revision>` | 2195 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_reveal_line` | `usize` | 2196 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_reveal_spans` | `Vec<Range<SourceOffset>>` | 2197 | — | — |
| `WorkspaceWindow` struct | field | `editor_page_anchors` | `Vec<ListOffset>` | 2198 | — | The page positions a page turn has visited, oldest first. The last entry is where the rea… |
| `WorkspaceWindow` struct | field | `editor_page_turn` | `EditorPageTurn` | 2209 | — | Where the page turn in flight is in its life, or [`EditorPageTurn::Idle`]. |
| `WorkspaceWindow` struct | field | `editor_page_anchor_geometry` | `Option<(f32, f32, f32)>` | 2215 | — | The geometry the page history was built against: `(viewport width, viewport height, row |
| `WorkspaceWindow` struct | field | `vertical_caret_column` | `Option<usize>` | 2223 | — | — |
| `WorkspaceWindow` struct | field | `vertical_caret_x` | `Option<f32>` | 2224 | — | — |
| `WorkspaceWindow` struct | field | `caret_reveal_generation` | `u64` | 2225 | — | Cancels the narrow far-offscreen Enter viewport animation when manual navigation takes |
| `WorkspaceWindow` struct | field | `editor_block_layouts` | `Rc<RefCell<Vec<EditorBlockLayout>>>` | 2228 | — | — |
| `WorkspaceWindow` struct | field | `editor_pointer_rows` | `Rc<RefCell<Vec<EditorPointerRowLayout>>>` | 2229 | — | — |
| `WorkspaceWindow` struct | field | `editor_pointer_rows_offset` | `Rc<RefCell<Option<ListOffset>>>` | 2230 | — | Logical list offset at the moment `editor_pointer_rows` was captured. The rows are read o… |
| `WorkspaceWindow` struct | field | `spotlight_results_content_height` | `Rc<Cell<f32>>` | 2235 | — | Intrinsic height of the Spotlight result rows, in CSS pixels, captured from the previous |
| `WorkspaceWindow` struct | field | `ime_document` | `Option<DocumentId>` | 2238 | — | — |
| `WorkspaceWindow` struct | field | `ime_marked_range` | `Option<Range<SourceOffset>>` | 2239 | — | — |
| `WorkspaceWindow` struct | field | `search_input_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2240 | — | Geometry/drag authority for whichever one-line search field is currently active. Only one |
| `WorkspaceWindow` struct | field | `search_mouse_selection_anchor_utf16` | `Option<usize>` | 2243 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_filter` | `SidebarFilterState` | 2244 | — | The sidebar's name filter. See [`SidebarFilterState`]. |
| `WorkspaceWindow` struct | field | `outline_filter` | `SidebarFilterState` | 2246 | — | The right pane's heading filter, painted in place of the pane's header strip. |
| `WorkspaceWindow` struct | field | `git_changes_filter` | `SidebarFilterState` | 2252 | — | The git source-control panel's changed-files filter (iteration 73, item 9). The same fiel… |
| `WorkspaceWindow` struct | field | `read_aloud_proxy` | `SidebarFilterState` | 2255 | — | The Read Aloud settings panel's proxy address (iteration 76). The same field again, for a… |
| `WorkspaceWindow` struct | field | `filter_bounds` | `Rc<RefCell<[Option<Bounds<Pixels>>; 4]>>` | 2262 | — | Where each filter's text was painted, for point-to-offset mapping, indexed by |
| `WorkspaceWindow` struct | field | `filter_mouse_selection_anchor_utf16` | `[Option<usize>; 4]` | 2270 | — | The UTF-16 offset a filter's drag-selection is anchored at, while the button is held, |
| `WorkspaceWindow` struct | field | `pending_outline_center` | `bool` | 2273 | — | Set when the outline should centre itself on the heading the caret is in, consumed by |
| `WorkspaceWindow` struct | field | `outline_last_active_row` | `Option<usize>` | 2279 | — | The outline row the pane painted as active on the last frame, so "the active heading chan… |
| `WorkspaceWindow` struct | field | `code_copied` | `Option<CodeCopyConfirmation>` | 2285 | — | The code block whose copy control is showing `COPIED`, if any. |
| `WorkspaceWindow` struct | field | `code_copy_token` | `u64` | 2291 | — | Monotone source of [`CodeCopyConfirmation::token`]. |
| `WorkspaceWindow` struct | field | `find_input_bounds` | `Rc<RefCell<[Option<Bounds<Pixels>>; 2]>>` | 2293 | — | Hit-test geometry for the find bar's two one-line fields, indexed by `find_field_slot`. |
| `WorkspaceWindow` struct | field | `find_mouse_selection_anchor` | `Option<usize>` | 2298 | — | The fixed end of a find-field drag-selection, in bytes into the focused field. |
| `WorkspaceWindow` struct | field | `git_history_list` | `ListState` | 2300 | — | — |
| `WorkspaceWindow` struct | field | `git_changes_list` | `ListState` | 2301 | — | — |
| `WorkspaceWindow` struct | field | `caret_visible` | `bool` | 2302 | — | — |
| `WorkspaceWindow` struct | field | `next_caret_toggle` | `Instant` | 2303 | — | — |
| `WorkspaceWindow` struct | field | `rename_edit` | `Option<RenameEdit>` | 2304 | — | — |
| `WorkspaceWindow` struct | field | `expected_self_rename` | `Option<ExpectedSelfRename>` | 2305 | — | — |
| `WorkspaceWindow` struct | field | `pending_rename_preview` | `Option<PendingRenamePreview>` | 2306 | — | — |
| `WorkspaceWindow` struct | field | `pending_git_rename` | `Option<PendingGitRenameDecision>` | 2307 | — | — |
| `WorkspaceWindow` struct | field | `git_rename_in_flight` | `Option<GitRenameInFlight>` | 2308 | — | — |
| `WorkspaceWindow` struct | field | `mouse_selection_anchor` | `Option<SourceOffset>` | 2309 | — | — |
| `WorkspaceWindow` struct | field | `editor_drag_autoscroll` | `Option<EditorDragAutoscroll>` | 2310 | — | Active drag-selection edge autoscroll, if the pointer is holding at an editor viewport ed… |
| `WorkspaceWindow` struct | field | `editor_drag_autoscroll_generation` | `u64` | 2313 | — | — |
| `WorkspaceWindow` struct | field | `context_menu` | `Option<ContextMenuState>` | 2314 | — | — |
| `WorkspaceWindow` struct | field | `media_session` | `MediaSession` | 2315 | — | The host-owned OS media session, and the transport commands it delivers. |
| `WorkspaceWindow` struct | field | `media_session_events` | `Receiver<MediaSessionEvent>` | 2322 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_generation` | `u64` | 2323 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_pending_key` | `Option<String>` | 2324 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_pending_preview` | `Option<(u64, FileTooltipPreview)>` | 2325 | — | Excerpt for a tooltip whose hover delay has not elapsed yet. |
| `WorkspaceWindow` struct | field | `file_tooltip_pending_details` | `Option<(u64, Vec<SharedString>)>` | 2332 | — | Extra detail lines for a tooltip whose hover delay has not elapsed yet. |
| `WorkspaceWindow` struct | field | `file_tooltip_overlay` | `Option<FileTooltipOverlay>` | 2339 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_open` | `bool` | 2340 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_query` | `String` | 2341 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_selection_utf16` | `Range<usize>` | 2342 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_selection_reversed` | `bool` | 2343 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_marked_range_utf16` | `Option<Range<usize>>` | 2344 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_focused` | `bool` | 2345 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2346 | — | — |
| `WorkspaceWindow` struct | field | `activity_rail_plugin_overflow_open` | `bool` | 2347 | — | True while the rail's plugin-overflow popup is open. |
| `WorkspaceWindow` struct | field | `settings_open` | `bool` | 2354 | — | — |
| `WorkspaceWindow` struct | field | `settings_section` | `SettingsSection` | 2355 | — | — |
| `WorkspaceWindow` struct | field | `font_picker` | `Option<FontSettingTarget>` | 2356 | — | — |
| `WorkspaceWindow` struct | field | `available_fonts` | `Vec<String>` | 2357 | — | — |
| `WorkspaceWindow` struct | field | `font_picker_list` | `ListState` | 2358 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_resize_active` | `bool` | 2359 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_resize_hovered` | `bool` | 2360 | — | True while the pointer is inside the sidebar resize grab band. Tracked separately from |
| `WorkspaceWindow` struct | field | `right_pane_resize_active` | `bool` | 2364 | — | True while the right pane's resize band owns the pointer gesture. |
| `WorkspaceWindow` struct | field | `right_pane_resize_hovered` | `bool` | 2366 | — | See `sidebar_resize_hovered`: the resize cursor must appear on hover as well as mid-drag,… |
| `WorkspaceWindow` struct | field | `right_pane_resize_origin` | `Option<(f32, f32)>` | 2369 | — | `(pointer_x, width)` in logical pixels, captured when the pane drag started. |
| `WorkspaceWindow` struct | field | `outline_list` | `ListState` | 2375 | — | Virtual list backing the right pane's outline. |
| `WorkspaceWindow` struct | field | `outline_list_offsets` | `Vec<usize>` | 2381 | — | Heading offsets currently spliced into `outline_list`, so a re-render can splice only the |
| `WorkspaceWindow` struct | field | `scrollbar_drag` | `Option<ScrollbarDrag>` | 2384 | — | — |
| `WorkspaceWindow` struct | field | `scroll_to_top_generation` | `u64` | 2385 | — | — |
| `WorkspaceWindow` struct | field | `editor_scroll_tween_generation` | `u64` | 2386 | — | Supersedes an in-flight editor scroll tween. |
| `WorkspaceWindow` struct | field | `editor_scroll_tween_request` | `Option<EditorScrollRequest>` | 2392 | — | A source line the next `tick` should animate to, and whether it belongs in the middle of… |
| `WorkspaceWindow` struct | field | `pending_tab_close` | `HashMap<DocumentId, Vec<TabId>>` | 2399 | — | — |
| `WorkspaceWindow` struct | field | `pending_file_operation` | `Option<PendingFileOperation>` | 2400 | — | — |
| `WorkspaceWindow` struct | field | `pending_vault_switch` | `Option<PendingVaultSwitch>` | 2401 | — | — |
| `WorkspaceWindow` struct | field | `external_workspace` | `Option<ExternalWorkspaceSession>` | 2402 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_exports` | `HashSet<DocumentId>` | 2403 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_save_targets` | `HashMap<DocumentId, std::path::PathBuf>` | 2404 | — | — |
| `WorkspaceWindow` struct | field | `external_close_prompt` | `Option<ExternalClosePrompt>` | 2405 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_remove_after_save` | `HashMap<DocumentId, VaultRelativePath>` | 2406 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_discard_after_save` | `HashMap<DocumentId, VaultRelativePath>` | 2407 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_remove_after_export` | `Option<VaultRelativePath>` | 2408 | — | — |
| `WorkspaceWindow` struct | field | `external_existence_checked_at` | `Option<Instant>` | 2409 | — | When the mirror statuses were last re-checked for *existence* only. The check is a `stat`… |
| `WorkspaceWindow` struct | field | `session_dirty_since` | `Option<Instant>` | 2413 | — | — |
| `WorkspaceWindow` struct | field | `last_live_view_state_capture` | `Option<Instant>` | 2414 | — | — |
| `WorkspaceWindow` struct | field | `last_persisted_session` | `VaultSession` | 2415 | — | — |
| `WorkspaceWindow` struct | field | `session_write_thread` | `Option<thread::JoinHandle<(VaultSession, Result<(), String>)>>` | 2416 | — | — |
| `WorkspaceWindow` struct | field | `decorations_dirty_since` | `Option<Instant>` | 2417 | — | — |
| `WorkspaceWindow` struct | field | `last_persisted_decorations` | `VaultDecorations` | 2418 | — | — |
| `WorkspaceWindow` struct | field | `decorations_write_thread` | `Option<thread::JoinHandle<(VaultDecorations, Result<(), String>)>>` | 2419 | — | — |
| `WorkspaceWindow` struct | field | `shell_profile` | `PersistedShellProfile` | 2420 | — | The shell profile id exactly as the vault stored it (ADR-0094). |
| `WorkspaceWindow` struct | field | `effective_shell` | `EffectiveShell` | 2426 | — | The resolved composition for this frame. Derived — never persisted, never an input. |
| `WorkspaceWindow` struct | field | `shell_dirty` | `bool` | 2428 | — | A profile change whose metadata write failed. The change is live in memory and is retried… |
| `WorkspaceWindow` struct | field | `shell_unknown_profile_noticed` | `bool` | 2431 | — | Whether the "unknown profile id" notice has been shown for this vault. One per open, not… |
| `WorkspaceWindow` struct | field | `shell_notice_deduper` | `ShellNoticeDeduper` | 2434 | — | Memo for shell notices, keyed by `(kind, profile, vault)`. |
| `WorkspaceWindow` struct | field | `follow_suspended_until_active_file` | `bool` | 2436 | — | Whether a manual sidebar scroll has suspended follow until the active file changes. |
| `WorkspaceWindow` struct | field | `_theme_appearance_subscription` | `gpui::Subscription` | 2442 | — | — |
| `WorkspaceWindow` struct | field | `_window_activation_subscription` | `gpui::Subscription` | 2443 | — | Re-checks the open document against disk whenever this window becomes active. The vault |
| `LinkDestination` enum | variant | `External` | `(String)` | 2454 | — | A destination the operating system's link handler opens. |
| `LinkDestination` enum | variant | `Vault` | `(VaultRelativePath, String)` | 2456 | — | A vault note, resolved against the tree the way a wikilink is. |
| `RenameWordClass` enum | variant | `Word` | — | 23834 | — | — |
| `RenameWordClass` enum | variant | `Space` | — | 23835 | — | — |
| `RenameWordClass` enum | variant | `Punctuation` | — | 23836 | — | — |
| `EditorScrollbarFrameUnits` struct | field | `total_units` | `f32` | 23852 | — | Whole-document source-line units, from the stable source-unit estimate. |
| `EditorScrollbarFrameUnits` struct | field | `visible_units` | `f32` | 23854 | — | Visible source-line units, always from the stable estimate — see `editor_scrollbar_frame_… |
| `EditorScrollbarFrameUnits` struct | field | `top_units` | `f32` | 23856 | — | Source-line position of the viewport top, from the measured rows when a capture exists. |
| `EditorScrollbarFrameUnits` struct | field | `at_real_bottom` | `bool` | 23858 | — | Whether the document end is genuinely on screen in this frame. |
| `EditorPositionAuthority` enum | variant | `Measured` | — | 23869 | — | The measured rows captured by the previous completed prepaint. |
| `EditorPositionAuthority` enum | variant | `Stable` | — | 23875 | — | The stable source-unit estimate, i.e. the position the app itself last named. |

<a id="f0-mods"></a>

### Modules

#### `caption` — lines 319–319 · 1 lines · 0 items

_No items._

#### `chrome_helpers` — lines 380–380 · 1 lines · 0 items

_No items._

#### `search_helpers` — lines 630–630 · 1 lines · 0 items

_No items._

#### `editor_page_math` — lines 633–633 · 1 lines · 0 items

_No items._

#### `fmt` — lines 669–669 · 1 lines · 0 items

_No items._

#### `external_flat` — lines 672–672 · 1 lines · 0 items

_No items._

#### `text_measure` — lines 689–689 · 1 lines · 0 items

_No items._

#### `landing` — lines 692–692 · 1 lines · 0 items

_No items._

#### `overlays` — lines 764–764 · 1 lines · 0 items

_No items._

#### `settings` — lines 849–849 · 1 lines · 0 items

_No items._

#### `editor_shaping` — lines 1304–1304 · 1 lines · 0 items

_No items._

#### `plugins` — lines 2460–2460 · 1 lines · 0 items

_No items._

#### `git` — lines 2462–2462 · 1 lines · 0 items

_No items._

#### `read_aloud` — lines 2464–2464 · 1 lines · 0 items

_No items._

#### `spellcheck` — lines 2466–2466 · 1 lines · 0 items

_No items._

#### `spelling` — lines 2470–2470 · 1 lines · 0 items

_No items._

#### `find` — lines 2472–2472 · 1 lines · 0 items

_No items._

#### `shell_policy` — lines 2476–2476 · 1 lines · 0 items

_No items._

#### `table_layout` — lines 22780–22780 · 1 lines · 0 items

_No items._

#### `editor_render` — lines 22783–22783 · 1 lines · 0 items

_No items._

#### `find_helpers` — lines 23820–23820 · 1 lines · 0 items

_No items._

#### `editor_pointer` — lines 23823–23823 · 1 lines · 0 items

_No items._

#### `text_utf16` — lines 23826–23826 · 1 lines · 0 items

_No items._

#### `rename_helpers` — lines 23829–23829 · 1 lines · 0 items

_No items._

#### `editor_scroll` — lines 23839–23839 · 1 lines · 0 items

_No items._

#### `ui_scale` — lines 23842–23842 · 1 lines · 0 items

_No items._

#### `read_aloud_helpers` — lines 23845–23845 · 1 lines · 0 items

_No items._

#### `lifecycle_helpers` — lines 23886–23886 · 1 lines · 0 items

_No items._

#### `vault_paths` — lines 23889–23889 · 1 lines · 0 items

_No items._

#### `tests` (test module) — lines 23892–23893 · 2 lines · 0 items

cfg(test)

_No items._

#### `iteration33_table_layout_tests` (test module) — lines 23895–23896 · 2 lines · 0 items

cfg(test)

_No items._

#### `iteration27_rename_tests` (test module) — lines 23898–23899 · 2 lines · 0 items

cfg(test)

_No items._

<a id="f0-consts"></a>

### Constants, statics, type aliases

| Lines | Vis | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- | --- |
| 155–155 | — | const | `EVENT_PUMP` | `const EVENT_PUMP: Duration` | — |
| 156–156 | — | const | `AUTOSAVE_DELAY` | `const AUTOSAVE_DELAY: Duration` | — |
| 157–157 | — | const | `SEARCH_DELAY` | `const SEARCH_DELAY: Duration` | — |
| 158–158 | — | const | `SPOTLIGHT_CONTENT_DELAY` | `const SPOTLIGHT_CONTENT_DELAY: Duration` | — |
| 159–159 | — | const | `CARET_BLINK` | `const CARET_BLINK: Duration` | — |
| 164–164 | — | const | `CARET_REVEAL_PRECISE_FRAMES` | `const CARET_REVEAL_PRECISE_FRAMES: u8` | — |
| 165–165 | — | const | `CARET_ENTER_SCROLL_FRAMES` | `const CARET_ENTER_SCROLL_FRAMES: u8` | — |
| 166–166 | — | const | `CARET_ENTER_SCROLL_FRAME` | `const CARET_ENTER_SCROLL_FRAME: Duration` | — |
| 167–167 | — | const | `SESSION_WRITE_DELAY` | `const SESSION_WRITE_DELAY: Duration` | — |
| 168–168 | — | const | `LIVE_VIEW_STATE_CAPTURE_INTERVAL` | `const LIVE_VIEW_STATE_CAPTURE_INTERVAL: Duration` | — |
| 169–169 | — | const | `SIDEBAR_VIEW_STATE_CAPTURE_INTERVAL` | `const SIDEBAR_VIEW_STATE_CAPTURE_INTERVAL: Duration` | — |
| 170–170 | — | const | `INDEX_HEALTH_RECHECK_DELAY` | `const INDEX_HEALTH_RECHECK_DELAY: Duration` | — |
| 176–176 | — | const | `EXTERNAL_EXISTENCE_POLL_INTERVAL` | `const EXTERNAL_EXISTENCE_POLL_INTERVAL: Duration` | — |
| 181–181 | — | const | `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` | `const EXTERNAL_EXISTENCE_ACTIVATION_FLOOR: Duration` | — |
| 182–182 | — | const | `SCROLLBAR_INSET` | `const SCROLLBAR_INSET: f32` | — |
| 183–183 | — | const | `SCROLLBAR_WIDTH` | `const SCROLLBAR_WIDTH: f32` | — |
| 184–184 | — | const | `SCROLLBAR_MIN_THUMB` | `const SCROLLBAR_MIN_THUMB: f32` | — |
| 191–191 | — | const | `SIDEBAR_RESIZE_GRAB_WIDTH` | `const SIDEBAR_RESIZE_GRAB_WIDTH: f32` | — |
| 192–192 | — | const | `SIDEBAR_RESIZE_GRAB_OUTSIDE` | `const SIDEBAR_RESIZE_GRAB_OUTSIDE: f32` | — |
| 193–193 | — | const | `SIDEBAR_RESIZE_GRAB_GROUP` | `const SIDEBAR_RESIZE_GRAB_GROUP: &str` | — |
| 195–206 | — | const | `SIDEBAR_FILTER_HEIGHT` | `const SIDEBAR_FILTER_HEIGHT: f32` | The sidebar name filter's row height and field height. |
| 208–213 | — | const | `GIT_CHANGE_ROW_HEIGHT` | `const GIT_CHANGE_ROW_HEIGHT: f32` | The height of one git change row, in points before the interface zoom (iteration 73, item… |
| 214–214 | — | const | `SIDEBAR_FILTER_INPUT_HEIGHT` | `const SIDEBAR_FILTER_INPUT_HEIGHT: f32` | — |
| 215–221 | — | const | `SIDEBAR_FILTER_CLEAR_SIZE` | `const SIDEBAR_FILTER_CLEAR_SIZE: f32` | The clear control's box, and the room the field keeps for it. |
| 222–222 | — | const | `SIDEBAR_FILTER_CLEAR_INSET` | `const SIDEBAR_FILTER_CLEAR_INSET: f32` | — |
| 223–224 | — | const | `SIDEBAR_FILTER_CLEAR_RESERVE` | `const SIDEBAR_FILTER_CLEAR_RESERVE: f32` | — |
| 226–233 | — | const | `FLAT_ROW_PREVIEW_MAX_CHARS` | `const FLAT_ROW_PREVIEW_MAX_CHARS: usize` | Character ceiling on a two-line flat row's text preview. |
| 235–240 | — | const | `FLAT_PREVIEW_WINDOW_BACK` | `const FLAT_PREVIEW_WINDOW_BACK: usize` | How far above the flat list's scroll top the warm preview window reaches. |
| 242–247 | — | const | `FLAT_PREVIEW_WINDOW_AHEAD` | `const FLAT_PREVIEW_WINDOW_AHEAD: usize` | How far below the flat list's scroll top the warm preview window reaches. |
| 249–254 | — | const | `FLAT_PREVIEW_CACHE_MAX` | `const FLAT_PREVIEW_CACHE_MAX: usize` | Upper bound on the preview cache, in rows. |
| 256–257 | — | const | `FLAT_TWO_LINE_LINE_HEIGHT` | `const FLAT_TWO_LINE_LINE_HEIGHT: f32` | Height of each of a two-line flat row's two text lines. |
| 259–261 | — | const | `FLAT_TWO_LINE_PREVIEW_SCALE` | `const FLAT_TWO_LINE_PREVIEW_SCALE: f32` | The preview line's text is a touch smaller than the name above it, as the sidebar's searc… |
| 263–263 | — | const | `INLINE_TITLE_FONT_SCALE` | `const INLINE_TITLE_FONT_SCALE: f32` | — |
| 264–264 | — | const | `INLINE_TITLE_ROW_HEIGHT` | `const INLINE_TITLE_ROW_HEIGHT: f32` | — |
| 265–267 | — | const | `INLINE_TITLE_BOTTOM_PADDING` | `const INLINE_TITLE_BOTTOM_PADDING: f32` | Vertical padding the inline title reserves under its single text line. Kept as a constant… |
| 268–268 | — | const | `TREE_DRAG_THRESHOLD_PX` | `const TREE_DRAG_THRESHOLD_PX: f32` | — |
| 269–269 | — | const | `ACTIVITY_RAIL_DRAG_THRESHOLD_PX` | `const ACTIVITY_RAIL_DRAG_THRESHOLD_PX: f32` | — |
| 270–275 | — | const | `TAB_DRAG_THRESHOLD_PX` | `const TAB_DRAG_THRESHOLD_PX: f32` | How far the pointer must travel along the tab strip before a press becomes a reorder drag. |
| 276–282 | — | const | `ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER` | `const ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER: [&str; 5]` | — |
| 283–283 | — | const | `EDITOR_TOOLBAR_HORIZONTAL_PADDING` | `const EDITOR_TOOLBAR_HORIZONTAL_PADDING: f32` | — |
| 284–291 | — | const | `TOPBAR_CONTROL_WIDTH` | `const TOPBAR_CONTROL_WIDTH: f32` | The box one control in the top command bar occupies, and the glyph inside it. |
| 292–292 | — | const | `TOPBAR_CONTROL_HEIGHT` | `const TOPBAR_CONTROL_HEIGHT: f32` | — |
| 293–293 | — | const | `TOPBAR_ICON_SIZE` | `const TOPBAR_ICON_SIZE: f32` | — |
| 294–294 | — | const | `EDITOR_TOOLBAR_CONTROL_GAP` | `const EDITOR_TOOLBAR_CONTROL_GAP: f32` | — |
| 295–302 | — | const | `NORMAL_TOPBAR_HEIGHT` | `const NORMAL_TOPBAR_HEIGHT: f32` | The top command bar's height, and therefore the y a popup anchored under it starts at. |
| 303–310 | — | const | `WINDOWS_CAPTION_BUTTON_WIDTH` | `const WINDOWS_CAPTION_BUTTON_WIDTH: f32` | Width of one Windows caption button. |
| 311–317 | — | const | `WINDOWS_FLOATING_CAPTION_HEIGHT` | `const WINDOWS_FLOATING_CAPTION_HEIGHT: f32` | Height given to the caption where a window has no topbar of its own to hang it from. |
| 322–322 | — | const | `TABBAR_HEIGHT` | `const TABBAR_HEIGHT: f32` | — |
| 324–329 | — | const | `STATUS_BAR_HEIGHT` | `const STATUS_BAR_HEIGHT: f32` | Height of the full-width bottom bar that carries the mode rail and the file readouts. |
| 331–336 | — | const | `RAIL_BUTTON_SIZE` | `const RAIL_BUTTON_SIZE: f32` | The mode rail is horizontal, inside the bottom bar: one row of controls reading left to r… |
| 337–337 | — | const | `RAIL_ICON_SIZE` | `const RAIL_ICON_SIZE: f32` | — |
| 338–338 | — | const | `RAIL_ITEM_GAP` | `const RAIL_ITEM_GAP: f32` | — |
| 339–339 | — | const | `RAIL_HORIZONTAL_PADDING` | `const RAIL_HORIZONTAL_PADDING: f32` | — |
| 341–346 | — | const | `RAIL_SECTION_DIVIDER_WIDTH` | `const RAIL_SECTION_DIVIDER_WIDTH: f32` | The rule between the system modes and the plugin commands. |
| 347–347 | — | const | `RAIL_SECTION_DIVIDER_HEIGHT` | `const RAIL_SECTION_DIVIDER_HEIGHT: f32` | — |
| 348–348 | — | const | `RAIL_SECTION_DIVIDER_ALPHA` | `const RAIL_SECTION_DIVIDER_ALPHA: f32` | — |
| 350–363 | — | const | `MAX_ACTIVITY_RAIL_PLUGIN_MODES` | `const MAX_ACTIVITY_RAIL_PLUGIN_MODES: usize` | How many plugin-contributed mode entries the rail will carry, and how many of them sit in… |
| 364–364 | — | const | `ACTIVITY_RAIL_INLINE_PLUGIN_MODES` | `const ACTIVITY_RAIL_INLINE_PLUGIN_MODES: usize` | — |
| 366–371 | — | const | `ACTIVITY_RAIL_OVERFLOW_COLUMNS` | `const ACTIVITY_RAIL_OVERFLOW_COLUMNS: usize` | How many overflow entries share a row in the rail's overflow popup. |
| 373–378 | — | type alias | `ActivityRailPluginEntry` | `type ActivityRailPluginEntry = (String, String, String)` | One plugin-contributed rail entry: `(persisted key, plugin id, command id)`. |
| 383–388 | — | const | `TOP_CHROME_COLLAPSED_WIDTH` | `const TOP_CHROME_COLLAPSED_WIDTH: f32` | Width of the topbar's left chrome while the sidebar is collapsed. |
| 390–396 | — | const | `SEARCH_MIN_INDEXED_QUERY_CHARS` | `const SEARCH_MIN_INDEXED_QUERY_CHARS: usize` | The shortest query the indexed search is asked to answer. |
| 397–397 | — | const | `GIT_HISTORY_POPUP_GAP` | `const GIT_HISTORY_POPUP_GAP: f32` | — |
| 398–398 | — | const | `EDITOR_SCROLL_FALLBACK_ROW_HEIGHT` | `const EDITOR_SCROLL_FALLBACK_ROW_HEIGHT: f32` | — |
| 403–403 | — | const | `EDITOR_DRAG_AUTOSCROLL_BAND` | `const EDITOR_DRAG_AUTOSCROLL_BAND: f32` | — |
| 404–404 | — | const | `EDITOR_DRAG_AUTOSCROLL_MAX_STEP` | `const EDITOR_DRAG_AUTOSCROLL_MAX_STEP: f32` | — |
| 405–405 | — | const | `EDITOR_DRAG_AUTOSCROLL_TICK` | `const EDITOR_DRAG_AUTOSCROLL_TICK: Duration` | — |
| 409–409 | — | const | `EDITOR_LIST_OVERDRAW_PX` | `const EDITOR_LIST_OVERDRAW_PX: f32` | — |
| 413–413 | — | const | `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | `const EDITOR_PREPARED_BLOCK_CACHE_LIMIT: usize` | — |
| 414–414 | — | const | `EDITOR_SHAPED_LINE_CACHE_LIMIT` | `const EDITOR_SHAPED_LINE_CACHE_LIMIT: usize` | — |
| 415–415 | — | const | `EDITOR_NUMBER_SHAPE_CACHE_LIMIT` | `const EDITOR_NUMBER_SHAPE_CACHE_LIMIT: usize` | — |
| 416–418 | — | const | `EDITOR_TABLE_METRICS_CACHE_LIMIT` | `const EDITOR_TABLE_METRICS_CACHE_LIMIT: usize` | How many tables keep their measured column widths between frames. Entries are tiny and a… |
| 419–420 | — | const | `TABLE_CELL_PADDING_X` | `const TABLE_CELL_PADDING_X: f32` | Horizontal padding inside a rendered table cell, in logical pixels at 100% zoom. |
| 421–422 | — | const | `TABLE_CELL_RULE_WIDTH` | `const TABLE_CELL_RULE_WIDTH: f32` | Width of the vertical rule drawn between two rendered table cells, in logical pixels. |
| 423–424 | — | const | `TABLE_ROW_EDGE_WIDTH` | `const TABLE_ROW_EDGE_WIDTH: f32` | Width of the border a table row draws along its own left and right edge, in logical pixel… |
| 425–425 | — | const | `TRANSFORM_PREVIEW_OVERDRAW_PX` | `const TRANSFORM_PREVIEW_OVERDRAW_PX: f32` | — |
| 426–426 | — | const | `GIT_STATUS_DELAY` | `const GIT_STATUS_DELAY: Duration` | — |
| 427–427 | — | const | `GIT_CHANGES_REFRESH_INTERVAL` | `const GIT_CHANGES_REFRESH_INTERVAL: Duration` | — |
| 428–428 | — | const | `GIT_HISTORY_LIMIT` | `const GIT_HISTORY_LIMIT: usize` | — |
| 429–429 | — | const | `MINIMAP_UPDATE_DELAY` | `const MINIMAP_UPDATE_DELAY: Duration` | — |
| 430–430 | — | const | `MINIMAP_RETRY_DELAY` | `const MINIMAP_RETRY_DELAY: Duration` | — |
| 431–431 | — | const | `MINIMAP_AUTO_LINE_THRESHOLD` | `const MINIMAP_AUTO_LINE_THRESHOLD: u32` | — |
| 432–432 | — | const | `MINIMAP_WHEEL_LINE_PX` | `const MINIMAP_WHEEL_LINE_PX: f32` | — |
| 433–433 | — | const | `MINIMAP_WHEEL_SCROLL_MULTIPLIER` | `const MINIMAP_WHEEL_SCROLL_MULTIPLIER: f32` | — |
| 434–434 | — | const | `MINIMAP_DRAG_THRESHOLD_PX` | `const MINIMAP_DRAG_THRESHOLD_PX: f32` | — |
| 435–435 | — | const | `SCROLL_TO_TOP_FRAMES` | `const SCROLL_TO_TOP_FRAMES: u8` | — |
| 436–436 | — | const | `SCROLL_TO_TOP_FRAME` | `const SCROLL_TO_TOP_FRAME: Duration` | — |
| 437–446 | — | const | `EDITOR_SCROLL_TWEEN_FRAMES` | `const EDITOR_SCROLL_TWEEN_FRAMES: u8` | An in-document scroll tween. Nine frames of 14 ms is about 126 ms: long enough that the e… |
| 447–447 | — | const | `EDITOR_SCROLL_TWEEN_FRAME` | `const EDITOR_SCROLL_TWEEN_FRAME: Duration` | — |
| 448–462 | — | const | `PAGE_SCROLL_OVERLAP_LINES` | `const PAGE_SCROLL_OVERLAP_LINES: f32` | How much of the previous screen a page turn leaves behind, in **lines of body text**. |
| 463–465 | — | const | `PAGE_SCROLL_HISTORY_LIMIT` | `const PAGE_SCROLL_HISTORY_LIMIT: usize` | How many page positions the history keeps. A reader walks forward and back over a handful… |
| 466–466 | — | const | `BASE_REM_SIZE` | `const BASE_REM_SIZE: f32` | — |
| 467–467 | — | const | `UI_ZOOM_STEP` | `const UI_ZOOM_STEP: f32` | — |
| 468–469 | — | const | `EDITOR_FONT_SIZE_STEP` | `const EDITOR_FONT_SIZE_STEP: f32` | One press of `Cmd+=` / `Cmd+-` while the note text owns the keyboard. |
| 470–472 | — | const | `EDITOR_FONT_SIZE_MIN` | `const EDITOR_FONT_SIZE_MIN: f32` | Bounds shared with the Settings window's editor-font control so the shortcut and the cont… |
| 473–473 | — | const | `EDITOR_FONT_SIZE_MAX` | `const EDITOR_FONT_SIZE_MAX: f32` | — |
| 474–476 | — | const | `FIND_FIELD_FONT_BASE` | `const FIND_FIELD_FONT_BASE: f32` | Base point size of the find bar's one-line fields. Shared by the renderer and the pointer… |
| 478–484 | — | const | `FIND_BAR_STANDARD_WIDTH` | `const FIND_BAR_STANDARD_WIDTH: f32` | The find bar's width when it is not spanning the editor. |
| 485–489 | — | const | `FIND_BAR_MIN_WIDTH` | `const FIND_BAR_MIN_WIDTH: f32` | The narrowest the bar may become. In full width it spans the editor, and on a narrow wind… |
| 490–491 | — | const | `FIND_BAR_EDGE_INSET` | `const FIND_BAR_EDGE_INSET: f32` | How far the full-width bar is inset from the editor's left edge. |
| 492–499 | — | const | `FIND_BAR_WIDEN_STRIP_WIDTH` | `const FIND_BAR_WIDEN_STRIP_WIDTH: f32` | The narrow vertical strip on the bar's left edge that switches its width. |
| 500–504 | — | const | `FIND_BAR_CONTROL_SIZE` | `const FIND_BAR_CONTROL_SIZE: f32` | Size of a square control in the bar's trailing action cluster. |
| 505–506 | — | const | `FIND_BAR_OPTION_SIZE` | `const FIND_BAR_OPTION_SIZE: f32` | Size of an option toggle (`Aa` / `W` / `.*`). |
| 507–513 | — | const | `FIND_BAR_OPTIONS_WIDTH` | `const FIND_BAR_OPTIONS_WIDTH: f32` | The width of the option column. |
| 514–515 | — | const | `FIND_BAR_GAP` | `const FIND_BAR_GAP: f32` | The bar's gap, used both between and inside its rows. |
| 516–518 | — | const | `FIND_BAR_OPTION_GAP` | `const FIND_BAR_OPTION_GAP: f32` | The tighter gap *inside* the option group, so `Aa W .*` reads as one cluster sitting left… |
| 519–523 | — | const | `FIND_BAR_ACTION_WIDTH` | `const FIND_BAR_ACTION_WIDTH: f32` | The width shared by the two text actions (`Find`, `Replace`). |
| 524–525 | — | const | `FIND_BAR_FIELD_COLUMN` | `const FIND_BAR_FIELD_COLUMN: usize` | Which entry of [`FIND_BAR_COLUMNS`] is the flexible text field. |
| 526–548 | — | const | `FIND_BAR_COLUMNS` | `const FIND_BAR_COLUMNS: [f32; 7]` | The find bar's column template, shared by the query row and the replace row. |
| 550–555 | — | const | `FIND_BAR_ALL_WIDTH` | `const FIND_BAR_ALL_WIDTH: f32` | The width of `All`, which spans the query row's last two columns including the gap betwee… |
| 557–562 | — | const | `_` | `const _: ()` | The template's one flexible column has to be the field's. |
| 564–565 | — | const | `FIND_EVENT_TTL` | `const FIND_EVENT_TTL: Duration` | How long a find-local event message replaces the counter before the counter comes back. |
| 567–572 | — | const | `FIND_EVENT_FADE` | `const FIND_EVENT_FADE: Duration` | How long the cross-fade between the counter and an event message takes. |
| 574–579 | — | const | `FIND_COUNT_ALPHA` | `const FIND_COUNT_ALPHA: f32` | The counter block's text alphas. |
| 580–580 | — | const | `FIND_COUNT_EMPTY_ALPHA` | `const FIND_COUNT_EMPTY_ALPHA: f32` | — |
| 581–581 | — | const | `FIND_EVENT_ALPHA` | `const FIND_EVENT_ALPHA: f32` | — |
| 583–590 | — | const | `FIND_REGEX_METACHARACTERS` | `const FIND_REGEX_METACHARACTERS: &[char]` | The characters a regex reads as syntax rather than as text to search for. |
| 592–597 | — | const | `FIND_END_OF_MATCHES_NOTICE` | `const FIND_END_OF_MATCHES_NOTICE: &str` | Shown when a stepper runs into the end of the match set. |
| 598–598 | — | const | `FIND_START_OF_MATCHES_NOTICE` | `const FIND_START_OF_MATCHES_NOTICE: &str` | — |
| 599–605 | — | const | `FIND_COUNT_PENDING_LABEL` | `const FIND_COUNT_PENDING_LABEL: &str` | The counter's reading while the match set does not belong to the note's current revision. |
| 606–608 | — | const | `FIND_NO_MORE_BELOW` | `const FIND_NO_MORE_BELOW: &str` | The same edge, appended to a replacement that did happen. Lower case, because it is the s… |
| 609–609 | — | const | `FIND_NO_MORE_ABOVE` | `const FIND_NO_MORE_ABOVE: &str` | — |
| 611–615 | — | const | `FIND_MATCH_OUTLINE_WIDTH` | `const FIND_MATCH_OUTLINE_WIDTH: f32` | The stroke around a find-bar match in the editor. |
| 616–621 | — | const | `FIND_MATCH_CORNER_RADIUS` | `const FIND_MATCH_CORNER_RADIUS: f32` | The corner radius of a match outline. |
| 623–628 | — | const | `TOOLTIP_PREVIEW_LINE_CHARS` | `const TOOLTIP_PREVIEW_LINE_CHARS: usize` | Characters of a tooltip preview that are assumed to fit on one wrapped line. |
| 636–642 | — | const | `SPINNER_GLYPH_STEP` | `const SPINNER_GLYPH_STEP: Duration` | How long one glyph of the shared `◐◓◑◒` busy indicator stays on screen. |
| 644–652 | — | const | `TREE_LABEL_OPTIONS` | `const TREE_LABEL_OPTIONS: [TreeLabelColor; 7]` | — |
| 654–666 | — | const | `TAB_LABEL_TINT_ALPHA` | `const TAB_LABEL_TINT_ALPHA: f32` | How strongly a tab's colour label tints its ground. |
| 667–667 | — | const | `TAB_LABEL_TINT_ALPHA_ACTIVE` | `const TAB_LABEL_TINT_ALPHA_ACTIVE: f32` | — |
| 953–960 | — | type alias | `SidebarFilterState` | `type SidebarFilterState = FilterField` | The sidebar's name filter and the right pane's heading filter. |
| 1957–1958 | — | const | `CODE_COPY_CONFIRMATION_TTL` | `const CODE_COPY_CONFIRMATION_TTL: Duration` | How long a code block's copy control reads `COPIED` before it goes back to `COPY`. |
| 1960–1965 | — | const | `CODE_COPY_CONTROL_MIN_WIDTH` | `const CODE_COPY_CONTROL_MIN_WIDTH: f32` | The copy control's width, sized for the longer of its two labels. |
| 1984–1986 | — | type alias | `CachedExclusions` | `type CachedExclusions = (DocumentId, Revision, Arc<[Range<SourceOffset>]>)` | The active document's non-prose ranges together with the document and revision they were… |

<a id="f0-tests"></a>

### Tests

0 test item(s) over 0 lines (0.0%) in 3 test module(s).

| Test module | Lines | Len | Tests | Items |
| --- | --- | ---: | ---: | ---: |
| `tests` | 23892–23893 | 2 | 0 | 0 |
| `iteration33_table_layout_tests` | 23895–23896 | 2 | 0 | 0 |
| `iteration27_rename_tests` | 23898–23899 | 2 | 0 | 0 |

_None._

<a id="f0-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 22787–23558 | 772 | — | &mut self | 31 | 7 | `render` | `impl Render for EditorSurface` |
| 21314–22080 | 767 | — | &mut self | 19 | 5 | `render_settings_content` | `impl WorkspaceWindow` |
| 15053–15575 | 523 | — | &mut self | 28 | 11 | `render_tree` | `impl WorkspaceWindow` |
| 15577–16079 | 503 | — | &mut self | 18 | 10 | `render_flat_files` | `impl WorkspaceWindow` |
| 20226–20708 | 483 | — | &mut self | 41 | 7 | `render_spotlight` | `impl WorkspaceWindow` |
| 3536–3994 | 459 | — | &mut self | 58 | 7 | `apply_event` | `impl WorkspaceWindow` |
| 2480–2927 | 448 | pub | — | 16 | 7 | `new` | `impl WorkspaceWindow` |
| 18001–18437 | 437 | — | &mut self | 11 | 8 | `render_global_search` | `impl WorkspaceWindow` |
| 5414–5752 | 339 | — | &mut self | 53 | 5 | `on_key_down` | `impl WorkspaceWindow` |
| 2929–3247 | 319 | — | &mut self | 43 | 4 | `tick` | `impl WorkspaceWindow` |
| 10849–11127 | 279 | — | &mut self | 31 | 8 | `apply_save_result` | `impl WorkspaceWindow` |
| 18730–18994 | 265 | — | &mut self | 12 | 10 | `render_tabbar` | `impl WorkspaceWindow` |
| 23562–23817 | 256 | — | &mut self | 5 | 3 | `render` | `impl Render for WorkspaceWindow` |
| 4546–4774 | 229 | — | &mut self | 20 | 8 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 4294–4505 | 212 | — | &mut self | 33 | 8 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 16319–16506 | 188 | — | &self | 5 | 5 | `render_filter_field` | `impl WorkspaceWindow` |
| 20794–20980 | 187 | — | &mut self | 12 | 5 | `render_vault_switcher` | `impl WorkspaceWindow` |
| 16508–16691 | 184 | — | &mut self | 9 | 8 | `render_sidebar` | `impl WorkspaceWindow` |
| 12380–12551 | 172 | — | &self | 17 | 4 | `scrollbar_metrics` | `impl WorkspaceWindow` |
| 19470–19639 | 170 | — | &mut self | 16 | 6 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 18439–18597 | 159 | — | &mut self | 10 | 8 | `render_document_breadcrumbs` | `impl WorkspaceWindow` |
| 8275–8425 | 151 | — | &mut self | 12 | 5 | `refresh_spotlight_fast` | `impl WorkspaceWindow` |
| 22082–22223 | 142 | — | &mut self | 1 | 1 | `render_settings_overlay` | `impl WorkspaceWindow` |
| 21082–21222 | 141 | — | &mut self | 3 | 6 | `render_font_picker` | `impl WorkspaceWindow` |
| 8858–8996 | 139 | — | &mut self | 16 | 9 | `apply_search_result` | `impl WorkspaceWindow` |
| 19809–19941 | 133 | — | &mut self | 1 | 4 | `render_status` | `impl WorkspaceWindow` |
| 8727–8856 | 130 | — | &mut self | 15 | 5 | `maybe_dispatch_search` | `impl WorkspaceWindow` |
| 18599–18728 | 130 | — | &mut self | 4 | 3 | `render_topbar` | `impl WorkspaceWindow` |
| 6229–6351 | 123 | — | &mut self | 29 | 5 | `handle_rename_key` | `impl WorkspaceWindow` |
| 16899–17015 | 117 | — | &mut self | 5 | 6 | `render_outline_pane` | `impl WorkspaceWindow` |
| 19229–19345 | 117 | — | &mut self | 15 | 8 | `sync_editor_list` | `impl WorkspaceWindow` |
| 6687–6800 | 114 | — | &mut self | 14 | 6 | `spawn_file_operation` | `impl WorkspaceWindow` |
| 8562–8674 | 113 | — | &mut self | 14 | 5 | `activate_search_selection` | `impl WorkspaceWindow` |
| 7863–7973 | 111 | — | &mut self | 22 | 4 | `handle_spotlight_key` | `impl WorkspaceWindow` |
| 1159–1260 | 102 | — | &self | 4 | 4 | `range_row_rects` | `impl EditorTextLayout` |
| 5992–6093 | 102 | — | &mut self | 10 | 7 | `reveal_active_caret` | `impl WorkspaceWindow` |
| 11610–11710 | 101 | — | &mut self | 12 | 4 | `finish_tree_drag` | `impl WorkspaceWindow` |
| 22610–22706 | 97 | — | &mut self | 3 | 4 | `bounds_for_range` | `impl EntityInputHandler for WorkspaceWindow` |
| 20119–20214 | 96 | — | &self | 1 | 2 | `render_spotlight_content_row` | `impl WorkspaceWindow` |
| 6467–6561 | 95 | — | &mut self | 10 | 2 | `commit_rename` | `impl WorkspaceWindow` |

_Showing 40 of 542 — raise `--max-rows` for the rest._

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 15053–15575 | 523 | 11 | 28 | `render_tree` | `impl WorkspaceWindow` |
| 15577–16079 | 503 | 10 | 18 | `render_flat_files` | `impl WorkspaceWindow` |
| 18730–18994 | 265 | 10 | 12 | `render_tabbar` | `impl WorkspaceWindow` |
| 8858–8996 | 139 | 9 | 16 | `apply_search_result` | `impl WorkspaceWindow` |
| 7077–7171 | 95 | 9 | 16 | `handle_vault_switcher_key` | `impl WorkspaceWindow` |
| 18001–18437 | 437 | 8 | 11 | `render_global_search` | `impl WorkspaceWindow` |
| 10849–11127 | 279 | 8 | 31 | `apply_save_result` | `impl WorkspaceWindow` |
| 4546–4774 | 229 | 8 | 20 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 4294–4505 | 212 | 8 | 33 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 16508–16691 | 184 | 8 | 9 | `render_sidebar` | `impl WorkspaceWindow` |
| 18439–18597 | 159 | 8 | 10 | `render_document_breadcrumbs` | `impl WorkspaceWindow` |
| 19229–19345 | 117 | 8 | 15 | `sync_editor_list` | `impl WorkspaceWindow` |
| 9999–10077 | 79 | 8 | 8 | `start_pending_editor_scroll_tween` | `impl WorkspaceWindow` |
| 13021–13073 | 53 | 8 | 6 | `on_save_note` | `impl WorkspaceWindow` |
| 19124–19172 | 49 | 8 | 5 | `page_control` | `impl WorkspaceWindow` |
| 22787–23558 | 772 | 7 | 31 | `render` | `impl Render for EditorSurface` |
| 20226–20708 | 483 | 7 | 41 | `render_spotlight` | `impl WorkspaceWindow` |
| 3536–3994 | 459 | 7 | 58 | `apply_event` | `impl WorkspaceWindow` |
| 2480–2927 | 448 | 7 | 16 | `new` | `impl WorkspaceWindow` |
| 5992–6093 | 102 | 7 | 10 | `reveal_active_caret` | `impl WorkspaceWindow` |
| 4199–4292 | 94 | 7 | 13 | `handle_external_deltas` | `impl WorkspaceWindow` |
| 13896–13973 | 78 | 7 | 9 | `spawn_create_with_parent` | `impl WorkspaceWindow` |
| 11250–11324 | 75 | 7 | 4 | `spawn_workspace_switch` | `impl WorkspaceWindow` |
| 5924–5968 | 45 | 7 | 4 | `animate_far_offscreen_enter_to_caret` | `impl WorkspaceWindow` |
| 6397–6433 | 37 | 7 | 6 | `default_rename_stem` | `impl WorkspaceWindow` |
| 19470–19639 | 170 | 6 | 16 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 21082–21222 | 141 | 6 | 3 | `render_font_picker` | `impl WorkspaceWindow` |
| 16899–17015 | 117 | 6 | 5 | `render_outline_pane` | `impl WorkspaceWindow` |
| 6687–6800 | 114 | 6 | 14 | `spawn_file_operation` | `impl WorkspaceWindow` |
| 14957–15051 | 95 | 6 | 13 | `confirm_external_close_save` | `impl WorkspaceWindow` |
| 19347–19415 | 69 | 6 | 6 | `scroll_editor_to_top` | `impl WorkspaceWindow` |
| 12733–12790 | 58 | 6 | 3 | `animate_editor_scroll_to_progress` | `impl WorkspaceWindow` |
| 7244–7285 | 42 | 6 | 4 | `begin_search_input_pointer` | `impl WorkspaceWindow` |
| 7490–7531 | 42 | 6 | 4 | `begin_filter_pointer` | `impl WorkspaceWindow` |
| 3261–3294 | 34 | 6 | 1 | `confirm_code_copy` | `impl WorkspaceWindow` |
| 14038–14070 | 33 | 6 | 3 | `save_copy` | `impl WorkspaceWindow` |
| 3296–3323 | 28 | 6 | 2 | `drain_open_requests` | `impl WorkspaceWindow` |
| 13546–13566 | 21 | 6 | 6 | `on_paste_plain_text` | `impl WorkspaceWindow` |
| 13567–13586 | 20 | 6 | 6 | `on_select_all` | `impl WorkspaceWindow` |
| 13492–13509 | 18 | 6 | 6 | `on_copy` | `impl WorkspaceWindow` |

_Showing 40 of 542 — raise `--max-rows` for the rest._

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 3536–3994 | 459 | 58 | 59 | 7 | `apply_event` | `impl WorkspaceWindow` |
| 5414–5752 | 339 | 53 | 54 | 5 | `on_key_down` | `impl WorkspaceWindow` |
| 2929–3247 | 319 | 43 | 44 | 4 | `tick` | `impl WorkspaceWindow` |
| 20226–20708 | 483 | 41 | 42 | 7 | `render_spotlight` | `impl WorkspaceWindow` |
| 4294–4505 | 212 | 33 | 34 | 8 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 22787–23558 | 772 | 31 | 32 | 7 | `render` | `impl Render for EditorSurface` |
| 10849–11127 | 279 | 31 | 32 | 8 | `apply_save_result` | `impl WorkspaceWindow` |
| 6229–6351 | 123 | 29 | 30 | 5 | `handle_rename_key` | `impl WorkspaceWindow` |
| 15053–15575 | 523 | 28 | 29 | 11 | `render_tree` | `impl WorkspaceWindow` |
| 7863–7973 | 111 | 22 | 23 | 4 | `handle_spotlight_key` | `impl WorkspaceWindow` |
| 4546–4774 | 229 | 20 | 21 | 8 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 21314–22080 | 767 | 19 | 20 | 5 | `render_settings_content` | `impl WorkspaceWindow` |
| 15577–16079 | 503 | 18 | 19 | 10 | `render_flat_files` | `impl WorkspaceWindow` |
| 12380–12551 | 172 | 17 | 18 | 4 | `scrollbar_metrics` | `impl WorkspaceWindow` |
| 2480–2927 | 448 | 16 | 17 | 7 | `new` | `impl WorkspaceWindow` |
| 19470–19639 | 170 | 16 | 17 | 6 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 8858–8996 | 139 | 16 | 17 | 9 | `apply_search_result` | `impl WorkspaceWindow` |
| 7077–7171 | 95 | 16 | 17 | 9 | `handle_vault_switcher_key` | `impl WorkspaceWindow` |
| 8727–8856 | 130 | 15 | 16 | 5 | `maybe_dispatch_search` | `impl WorkspaceWindow` |
| 19229–19345 | 117 | 15 | 16 | 8 | `sync_editor_list` | `impl WorkspaceWindow` |
| 6687–6800 | 114 | 14 | 15 | 6 | `spawn_file_operation` | `impl WorkspaceWindow` |
| 8562–8674 | 113 | 14 | 15 | 5 | `activate_search_selection` | `impl WorkspaceWindow` |
| 6921–6991 | 71 | 14 | 15 | 2 | `handle_global_search_key` | `impl WorkspaceWindow` |
| 14957–15051 | 95 | 13 | 14 | 6 | `confirm_external_close_save` | `impl WorkspaceWindow` |
| 4199–4292 | 94 | 13 | 14 | 7 | `handle_external_deltas` | `impl WorkspaceWindow` |
| 18730–18994 | 265 | 12 | 13 | 10 | `render_tabbar` | `impl WorkspaceWindow` |
| 20794–20980 | 187 | 12 | 13 | 5 | `render_vault_switcher` | `impl WorkspaceWindow` |
| 8275–8425 | 151 | 12 | 13 | 5 | `refresh_spotlight_fast` | `impl WorkspaceWindow` |
| 11610–11710 | 101 | 12 | 13 | 4 | `finish_tree_drag` | `impl WorkspaceWindow` |
| 22514–22608 | 95 | 12 | 13 | 3 | `replace_and_mark_text_in_range` | `impl EntityInputHandler for WorkspaceWindow` |
| 18001–18437 | 437 | 11 | 12 | 8 | `render_global_search` | `impl WorkspaceWindow` |
| 22441–22512 | 72 | 11 | 12 | 4 | `replace_text_in_range` | `impl EntityInputHandler for WorkspaceWindow` |
| 7610–7664 | 55 | 11 | 12 | 4 | `handle_filter_key` | `impl WorkspaceWindow` |
| 8522–8560 | 39 | 11 | 12 | 2 | `execute_spotlight_command` | `impl WorkspaceWindow` |
| 18439–18597 | 159 | 10 | 11 | 8 | `render_document_breadcrumbs` | `impl WorkspaceWindow` |
| 5992–6093 | 102 | 10 | 11 | 7 | `reveal_active_caret` | `impl WorkspaceWindow` |
| 6467–6561 | 95 | 10 | 11 | 2 | `commit_rename` | `impl WorkspaceWindow` |
| 14158–14217 | 60 | 10 | 11 | 5 | `maybe_persist_session` | `impl WorkspaceWindow` |
| 14234–14292 | 59 | 10 | 11 | 5 | `maybe_persist_decorations` | `impl WorkspaceWindow` |
| 19943–19987 | 45 | 10 | 11 | 2 | `render_activity_rail` | `impl WorkspaceWindow` |

_Showing 40 of 542 — raise `--max-rows` for the rest._

**`.unwrap()` / `.expect()` sites** — panic paths

| Lines | Len | Sites | Name | Parent |
| --- | ---: | ---: | --- | --- |
| 6467–6561 | 95 | 2 | `commit_rename` | `impl WorkspaceWindow` |
| 1529–1567 | 39 | 2 | `get_or_insert_with` | `impl EditorPreparedBlockCache` |
| 1601–1636 | 36 | 2 | `get_or_insert_with` | `impl EditorShapedLineCache` |
| 1670–1705 | 36 | 2 | `get_or_insert_with` | `impl EditorNumberShapeCache` |
| 4546–4774 | 229 | 1 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 14158–14217 | 60 | 1 | `maybe_persist_session` | `impl WorkspaceWindow` |
| 14234–14292 | 59 | 1 | `maybe_persist_decorations` | `impl WorkspaceWindow` |
| 6638–6652 | 15 | 1 | `advance_pending_file_operation` | `impl WorkspaceWindow` |
| 11222–11236 | 15 | 1 | `advance_pending_vault_switch` | `impl WorkspaceWindow` |

<a id="f0-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

542 node(s), 975 resolved edge(s). 4323 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

| Name | Line | Kind | Callers | Called by (sample) |
| --- | ---: | --- | ---: | --- |
| `show_notice` | 3254 | method | 37 | `tick`, `apply_event`, `handle_external_deltas`, `navigate_to_file`, `navigate_history` |
| `reset_caret_blink` | 3249 | method | 24 | `navigate_to_file`, `open_empty_tab`, `activate_tab_flow`, `navigate_history`, `begin_editor_selection` |
| `editor_is_historical_preview` | 10720 | method | 19 | `capture_active_view_state`, `capture_live_view_state_if_changed`, `begin_editor_selection`, `begin_editor_click_selection`, `extend_editor_selection` |
| `mark_session_dirty` | 14148 | method | 19 | `apply_event`, `apply_reconciled_vault`, `navigate_to_file`, `open_empty_tab`, `activate_tab_flow` |
| `search_accepts_platform_input` | 7173 | method | 16 | `update_search_input_drag`, `on_undo`, `on_redo`, `on_copy`, `on_cut` |
| `persist_app_settings` | 11750 | method | 16 | `commit_read_aloud_proxy`, `toggle_loose_search`, `set_editor_font_size`, `toggle_reading_mode`, `toggle_show_markdown_source` |
| `vault_switcher_accepts_platform_input` | 6993 | method | 15 | `on_key_down`, `zoom_shortcut_targets_editor`, `on_copy`, `on_cut`, `on_paste` |
| `active_filter_target` | 7389 | method | 14 | `on_key_down`, `on_copy`, `on_cut`, `on_paste`, `on_paste_plain_text` |
| `normalized_search_input_utf16_range` | 7188 | method | 13 | `search_input_caret_utf16`, `begin_search_input_pointer`, `move_search_input_caret`, `move_search_input_caret_to_edge`, `replace_search_input_text` |
| `filter_field` | 7334 | method | 12 | `active_filter_target`, `filter_accepts_platform_input`, `filter_utf16_for_point`, `begin_filter_pointer`, `update_filter_drag` |
| `filter_field_mut` | 7344 | method | 12 | `focus_filter`, `release_filter_fields`, `begin_filter_pointer`, `update_filter_drag`, `move_filter_caret` |
| `invalidate_search_dispatch` | 8025 | method | 11 | `search_query_mutated`, `close_spotlight`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |
| `editor_is_read_only` | 9380 | method | 10 | `toggle_task_checkbox_at`, `on_key_down`, `editor_accepts_platform_input`, `formatting_targets_editor`, `cut_editor_selection` |
| `persist_vault_metadata` | 11712 | method | 10 | `apply_event`, `ensure_manual_tree_order_seeded`, `ensure_manual_flat_file_order_seeded`, `rewrite_vault_metadata_path_prefix`, `remove_vault_metadata_path_prefix` |
| `sync_reveal_to_active_cursor` | 5833 | method | 9 | `toggle_task_checkbox_at`, `on_key_down`, `platform_edit_applied`, `apply_markdown_wrap`, `apply_markdown_separator` |
| `refresh_spotlight_fast` | 8275 | method | 9 | `apply_reconciled_vault`, `search_query_mutated`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |
| `editor_focus_mode_active` | 19030 | method | 9 | `navigate_to_file`, `maybe_dispatch_minimap`, `minimap_should_reserve`, `persist_vault_presentation`, `render_topbar` |
| `normalized_vault_switcher_utf16_range` | 6997 | method | 8 | `vault_switcher_caret_utf16`, `replace_vault_switcher_text`, `handle_vault_switcher_key`, `vault_switcher_selected_text`, `text_for_range` |
| `queue_save` | 10798 | method | 8 | `begin_file_operation`, `maybe_autosave`, `apply_save_result`, `request_vault_switch`, `on_save_note` |
| `scrollbar_metrics` | 12380 | method | 8 | `minimap_scroll_progress`, `begin_minimap_gesture`, `update_minimap_drag`, `begin_scrollbar_drag`, `jump_scrollbar_from_pointer` |
| `capture_active_view_state` | 4957 | method | 6 | `navigate_to_file`, `open_empty_tab`, `activate_tab_flow`, `navigate_history`, `close_tab` |
| `refresh_global_search_fast` | 8427 | method | 6 | `apply_reconciled_vault`, `search_query_mutated`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |
| `navigate_to_file` | 4813 | method | 5 | `apply_event`, `spawn_open_note`, `activate_search_selection`, `open_link_at`, `activate_search_result_row` |
| `restore_active_view_state` | 5045 | method | 5 | `apply_event`, `navigate_to_file`, `activate_tab_flow`, `navigate_history`, `close_tab` |
| `commit_rename` | 6467 | method | 5 | `on_tree_click`, `handle_rename_key`, `on_quick_open`, `activate_global_search`, `toggle_editor_focus_mode` |
| `replace_vault_switcher_text` | 7028 | method | 5 | `handle_vault_switcher_key`, `cut_vault_switcher_selection`, `paste_vault_switcher_clipboard`, `replace_text_in_range`, `replace_and_mark_text_in_range` |
| `search_input_caret_utf16` | 7196 | method | 5 | `search_input_utf16_for_point`, `update_search_input_drag`, `delete_search_input_text`, `render_global_search`, `render_spotlight` |
| `set_search_input_selection` | 7210 | method | 5 | `begin_search_input_pointer`, `update_search_input_drag`, `move_search_input_caret`, `move_search_input_caret_to_edge`, `replace_search_input_text` |
| `replace_search_input_text` | 7790 | method | 5 | `delete_search_input_text`, `cut_search_input_selection`, `paste_search_input_clipboard`, `replace_text_in_range`, `replace_and_mark_text_in_range` |
| `show_read_only_edit_notice` | 9407 | method | 5 | `on_key_down`, `cut_editor_selection`, `paste_editor_clipboard_inner`, `replace_text_in_range`, `replace_and_mark_text_in_range` |
| `reset_minimap_for_navigation` | 9425 | method | 5 | `reload_document_preserving_view`, `navigate_to_file`, `open_empty_tab`, `activate_tab_flow`, `navigate_history` |
| `apply_markdown_wrap` | 13128 | method | 5 | `on_key_down`, `on_toggle_bold`, `on_toggle_italic`, `on_toggle_strikethrough`, `on_toggle_inline_code` |
| `schedule_session_write` | 14139 | method | 5 | `capture_active_view_state`, `capture_live_view_state_if_changed`, `mark_session_dirty`, `capture_sidebar_view_state_if_changed`, `finish_scroll_editor_to_top` |
| `request_sidebar_reveal_for_active_file` | 14405 | method | 5 | `navigate_to_file`, `activate_tab_flow`, `navigate_history`, `enter_sidebar_file_view`, `close_tab` |
| `ensure_note_loaded` | 4776 | method | 4 | `navigate_to_file`, `activate_tab_flow`, `navigate_history`, `close_tab` |
| `begin_file_operation` | 6563 | method | 4 | `commit_rename`, `finish_move_destination`, `begin_trash`, `finish_tree_drag` |
| `replace_filter_text` | 7570 | method | 4 | `cut_filter_selection`, `paste_filter_clipboard`, `replace_text_in_range`, `replace_and_mark_text_in_range` |
| `apply_search_input_history` | 7778 | method | 4 | `handle_global_search_key`, `handle_spotlight_key`, `on_undo`, `on_redo` |
| `search_options_changed` | 8068 | method | 4 | `toggle_loose_search`, `toggle_regex_search`, `toggle_search_case`, `toggle_search_whole_word` |
| `display_name_for_path` | 8200 | method | 4 | `refresh_spotlight_fast`, `enter_current_file_spotlight_scope`, `prepare_search_result_rows`, `render_tabbar` |

_Showing 40 of 79 — raise `--max-rows` for the rest._

_11 name(s) reached the caller threshold but are defined more than once (`next_stamp`, `compact_lru_if_needed`, `prune`, `next_stamp`, `compact_lru_if_needed`, `prune`, `next_stamp`, `compact_lru_if_needed`, `prune`, `new`, `new`), so their
in-degree describes the name rather than any one function. They are listed under the
collisions below instead._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

| Name | Lines | Len | Callees | Calls (sample) |
| --- | --- | ---: | ---: | --- |
| `render` | 23562–23817 | 256 | 51 | `editor_focus_mode_active`, `on_close_tab`, `on_copy`, `on_cut`, `on_insert_separator`, `on_keep_mine` |
| `tick` | 2929–3247 | 319 | 25 | `apply_deferred_session_dirty`, `apply_event`, `apply_minimap_result`, `apply_save_result`, `apply_search_highlight_result`, `apply_search_result` |
| `on_key_down` | 5414–5752 | 339 | 21 | `active_caret_is_far_offscreen`, `active_filter_target`, `animate_far_offscreen_enter_to_caret`, `apply_markdown_wrap`, `cancel_pending_caret_reveal`, `document_language_for_path` |
| `apply_event` | 3536–3994 | 459 | 16 | `advance_pending_file_operation`, `apply_pending_search_jump`, `apply_reconciled_vault`, `begin_rename_on`, `close_pending_tabs_for_document`, `expand_tree_ancestors_for_file` |
| `apply_save_result` | 10849–11127 | 279 | 13 | `advance_pending_file_operation`, `advance_pending_vault_switch`, `cancel_pending_file_operation_for`, `cancel_pending_vault_switch_for`, `close_pending_tabs_for_document`, `confirm_external_close_save` |
| `navigate_to_file` | 4813–4863 | 51 | 12 | `apply_pending_search_jump`, `capture_active_view_state`, `editor_focus_mode_active`, `ensure_note_loaded`, `mark_session_dirty`, `persist_vault_presentation` |
| `execute_spotlight_command` | 8522–8560 | 39 | 11 | `close_spotlight`, `enter_current_file_spotlight_scope`, `mark_session_dirty`, `on_new_folder`, `on_new_note`, `on_open_settings` |
| `render_sidebar` | 16508–16691 | 184 | 11 | `collapse_tree_button`, `new_folder_button`, `new_note_button`, `render_flat_files`, `render_global_search`, `render_sidebar_filter` |
| `prepare_editor_surface` | 19470–19639 | 170 | 11 | `cancel_pending_caret_reveal`, `centre_editor_list_on_top`, `centred_scroll_row_offset`, `document_language_for_path`, `editor_block_for_offset`, `ensure_active_caret_visible_after_edit` |
| `handle_spotlight_key` | 7863–7973 | 111 | 10 | `activate_search_selection`, `apply_search_input_history`, `close_spotlight`, `delete_search_input_text`, `enter_current_file_spotlight_scope`, `enter_spotlight_scope` |

**Name collisions** — the same name defined more than once. Every edge to an
`ambiguous` name is ambiguous in this map; a `cfg` alternative pair is one function
per target and is not.

| Name | Definitions | Note | Locations |
| --- | ---: | --- | --- |
| `compact_lru_if_needed` | 3 | ambiguous | impl EditorPreparedBlockCache:1569, impl EditorShapedLineCache:1638, impl EditorNumberShapeCache:1707 |
| `get_or_insert_with` | 3 | ambiguous | impl EditorPreparedBlockCache:1529, impl EditorShapedLineCache:1601, impl EditorNumberShapeCache:1670 |
| `new` | 2 | ambiguous | impl EditorSurface:1757, impl WorkspaceWindow:2480 |
| `next_stamp` | 3 | ambiguous | impl EditorPreparedBlockCache:1524, impl EditorShapedLineCache:1596, impl EditorNumberShapeCache:1665 |
| `prune` | 3 | ambiguous | impl EditorPreparedBlockCache:1577, impl EditorShapedLineCache:1646, impl EditorNumberShapeCache:1715 |
| `render` | 2 | ambiguous | impl Render for EditorSurface:22787, impl Render for WorkspaceWindow:23562 |
| `title` | 2 | ambiguous | impl SettingsSection:787, impl FontSettingTarget:839 |

**Isolated** — 34 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `title` | method | 787–799 | — | `impl SettingsSection` |
| `preference` | method | 801–813 | — | `impl SettingsSection` |
| `title` | method | 839–846 | — | `impl FontSettingTarget` |
| `source` | method | 983–990 | — | `impl FileOperationKind` |
| `progress_message` | method | 992–999 | — | `impl FileOperationKind` |
| `index_for_position` | method | 1262–1282 | — | `impl EditorTextLayout` |
| `block` | method | 1299–1301 | — | `impl EditorBlockLayout` |
| `get` | method | 1490–1502 | — | `impl EditorTableMetricsCache` |
| `insert` | method | 1504–1520 | — | `impl EditorTableMetricsCache` |
| `confirm_code_copy` | method | 3261–3294 | — | `impl WorkspaceWindow` |
| `begin_move` | method | 6802–6815 | — | `impl WorkspaceWindow` |
| `reveal_in_file_manager` | method | 6880–6895 | — | `impl WorkspaceWindow` |
| `end_search_input_drag` | method | 7318–7320 | — | `impl WorkspaceWindow` |
| `end_filter_drag` | method | 7557–7559 | — | `impl WorkspaceWindow` |
| `caret_offset_after_edit` | method | 9085–9090 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_list_offset` | method | 9719–9740 | — | `impl WorkspaceWindow` |
| `live_position_for_historical_offset` | method | 10731–10758 | — | `impl WorkspaceWindow` |
| `begin_tree_drag_candidate` | method | 11578–11590 | — | `impl WorkspaceWindow` |
| `update_tree_drag` | method | 11592–11608 | — | `impl WorkspaceWindow` |
| `close_settings` | method | 11954–11960 | — | `impl WorkspaceWindow` |
| `begin_sidebar_resize` | method | 11962–11965 | — | `impl WorkspaceWindow` |
| `update_sidebar_resize` | method | 11979–11991 | — | `impl WorkspaceWindow` |
| `toggle_right_pane` | method | 12013–12016 | — | `impl WorkspaceWindow` |
| `begin_right_pane_resize` | method | 12063–12071 | — | `impl WorkspaceWindow` |
| `update_right_pane_resize` | method | 12079–12093 | — | `impl WorkspaceWindow` |
| `context_create_parent` | method | 13886–13894 | — | `impl WorkspaceWindow` |
| `install_sidebar_scroll_handlers` | method | 14481–14529 | — | `impl WorkspaceWindow` |
| `begin_activity_rail_drag` | method | 16126–16132 | — | `impl WorkspaceWindow` |
| `update_activity_rail_drag` | method | 16134–16150 | — | `impl WorkspaceWindow` |
| `begin_tab_drag_candidate` | method | 16208–16216 | — | `impl WorkspaceWindow` |
| `update_tab_drag` | method | 16218–16235 | — | `impl WorkspaceWindow` |
| `set_tab_drag_hover` | method | 16249–16274 | pub(super) | `impl WorkspaceWindow` |
| `scroll_editor_to_bottom` | method | 19439–19468 | — | `impl WorkspaceWindow` |
| `focus_handle` | method | 22775–22777 | — | `impl Focusable for WorkspaceWindow` |

</details>

<a id="f0-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

| Items | Span | Lines | % file | Sample |
| ---: | --- | ---: | ---: | --- |
| 500 | 815–23817 | 20863 | 87.3% | `from_preference`, `plugin_manifest_color`, `len`, `line_height` |

<details><summary>Cluster membership</summary>

**Cluster 1 — 500 items**

- `from_preference` — 815–827
- `plugin_manifest_color` — 852–866
- `len` — 1028–1033
- `line_height` — 1035–1040
- `bounds` — 1042–1049
- `position_for_index` — 1051–1063
- `starts_a_wrapped_row` — 1065–1086
- `caret_position_for_index` — 1088–1103
- `spoken_row_extent` — 1105–1157
- `range_row_rects` — 1159–1260
- `text` — 1361–1369
- `next_stamp` — 1524–1527
- `get_or_insert_with` — 1529–1567
- `compact_lru_if_needed` — 1569–1575
- `prune` — 1577–1592
- `next_stamp` — 1596–1599
- `get_or_insert_with` — 1601–1636
- `compact_lru_if_needed` — 1638–1644
- `prune` — 1646–1661
- `next_stamp` — 1665–1668
- `get_or_insert_with` — 1670–1705
- `compact_lru_if_needed` — 1707–1713
- `prune` — 1715–1730
- `new` — 1757–1774
- `projection_generation` — 1776–1786
- `typography_generation` — 1788–1808
- `editor_text_metrics` — 1810–1847
- `new` — 2480–2927
- `tick` — 2929–3247
- `reset_caret_blink` — 3249–3252
- `show_notice` — 3254–3259
- `drain_open_requests` — 3296–3323
- `spawn_import_external_paths` — 3325–3373
- `vault_display_name` — 3416–3425
- `drain_media_session_events` — 3427–3465
- `sync_media_session` — 3467–3524
- `active_document_file_name` — 3526–3534
- `apply_event` — 3536–3994
- `apply_reconciled_vault` — 3996–4068
- `request_external_observation` — 4070–4086
- `revalidate_active_document_on_activation` — 4088–4111
- `reload_document_preserving_view` — 4113–4161
- `revalidate_loaded_documents_from_hints` — 4163–4197
- `handle_external_deltas` — 4199–4292
- `reindex_vault_deltas` — 4294–4505
- `expected_search_index_files` — 4507–4544
- `maybe_reconcile_index_health` — 4546–4774
- `ensure_note_loaded` — 4776–4811
- `navigate_to_file` — 4813–4863
- `spawn_open_note` — 4865–4868
- `open_empty_tab` — 4870–4882
- `activate_tab_flow` — 4884–4915
- `navigate_history` — 4917–4955
- `capture_active_view_state` — 4957–4988
- `capture_live_view_state_if_changed` — 4990–5043
- `restore_active_view_state` — 5045–5093
- `on_tree_click` — 5095–5125
- `toggle_tree_folder` — 5127–5140
- `on_tree_double_click` — 5142–5157
- `toggle_task_checkbox_at` — 5159–5190
- _… and 440 more_

</details>

**Name-prefix regions of `impl WorkspaceWindow`** — the first `snake_case` word of each method name.
A cheap view of the themes the impl mixes; a prefix with many methods and many lines is
a module waiting to be extracted. Percentages are of the impl's method lines, not of its
whole span.

| Prefix | Methods | Lines | % of methods | Span |
| --- | ---: | ---: | ---: | --- |
| `render_…` | 34 | 5336 | 27.7% | 12837–22223 |
| `apply_…` | 15 | 1280 | 6.6% | 3536–21038 |
| `editor_…` | 32 | 728 | 3.8% | 5301–19034 |
| `on_…` | 40 | 718 | 3.7% | 5095–14074 |
| `maybe_…` | 7 | 626 | 3.3% | 4546–14292 |
| `handle_…` | 7 | 561 | 2.9% | 4199–7973 |
| `new_…` | 3 | 506 | 2.6% | 2480–17637 |
| `begin_…` | 18 | 474 | 2.5% | 5192–16216 |
| `request_…` | 14 | 441 | 2.3% | 4070–14920 |
| `spawn_…` | 9 | 385 | 2.0% | 3325–14818 |
| `sync_…` | 11 | 383 | 2.0% | 3467–19345 |
| `tick_…` | 2 | 354 | 1.8% | 2929–5387 |
| `reveal_…` | 8 | 264 | 1.4% | 3383–17978 |
| `toggle_…` | 16 | 239 | 1.2% | 5127–19101 |
| `update_…` | 10 | 239 | 1.2% | 5312–16235 |
| `finish_…` | 7 | 237 | 1.2% | 5775–19437 |
| `refresh_…` | 3 | 230 | 1.2% | 8238–8469 |
| `activate_…` | 5 | 227 | 1.2% | 4884–17999 |
| `prepare_…` | 2 | 221 | 1.1% | 17863–19639 |
| `reindex_…` | 1 | 212 | 1.1% | 4294–4505 |
| `rail_…` | 6 | 211 | 1.1% | 17343–20042 |
| `scroll_…` | 6 | 196 | 1.0% | 9699–19468 |
| `scrollbar_…` | 2 | 186 | 1.0% | 10559–12551 |
| `set_…` | 11 | 185 | 1.0% | 7019–21026 |
| `capture_…` | 5 | 163 | 0.8% | 4957–14793 |
| `minimap_…` | 9 | 163 | 0.8% | 9540–10600 |
| `move_…` | 6 | 142 | 0.7% | 6095–8002 |
| `search_…` | 10 | 133 | 0.7% | 7173–13388 |
| `confirm_…` | 2 | 129 | 0.7% | 3261–15051 |
| `settings_…` | 4 | 128 | 0.7% | 21040–21312 |
| `open_…` | 5 | 116 | 0.6% | 4870–11952 |
| `page_…` | 2 | 116 | 0.6% | 10107–19172 |
| `replace_…` | 3 | 116 | 0.6% | 7028–7841 |
| `commit_…` | 2 | 107 | 0.6% | 6467–7374 |
| `animate_…` | 2 | 103 | 0.5% | 5924–12790 |
| `ensure_…` | 5 | 98 | 0.5% | 4776–11387 |
| `right_…` | 5 | 96 | 0.5% | 12002–17151 |
| `status_…` | 3 | 92 | 0.5% | 17153–19807 |
| `navigate_…` | 2 | 90 | 0.5% | 4813–4955 |
| `close_…` | 5 | 88 | 0.5% | 8004–14104 |
| `place_…` | 2 | 88 | 0.5% | 11460–11548 |
| `paste_…` | 7 | 86 | 0.4% | 6376–13473 |
| `start_…` | 1 | 79 | 0.4% | 9999–10077 |
| `queue_…` | 3 | 75 | 0.4% | 5852–14943 |
| `restore_…` | 3 | 75 | 0.4% | 5045–14732 |
| `sidebar_…` | 4 | 74 | 0.4% | 7404–17341 |
| `reload_…` | 2 | 73 | 0.4% | 4113–14032 |
| `remove_…` | 2 | 70 | 0.4% | 11429–14897 |
| `drain_…` | 2 | 67 | 0.3% | 3296–3465 |
| `cut_…` | 5 | 66 | 0.3% | 6364–13404 |
| `edit_…` | 1 | 64 | 0.3% | 13587–13650 |
| `collapse_…` | 1 | 63 | 0.3% | 17255–17317 |
| `enter_…` | 3 | 63 | 0.3% | 8471–11821 |
| `top_…` | 1 | 60 | 0.3% | 17639–17698 |
| `active_…` | 3 | 59 | 0.3% | 3526–7398 |
| `centre_…` | 2 | 59 | 0.3% | 9799–16897 |
| `filter_…` | 5 | 59 | 0.3% | 7334–7455 |
| `revalidate_…` | 2 | 59 | 0.3% | 4088–4197 |
| `focus_…` | 2 | 52 | 0.3% | 6435–7477 |
| `arm_…` | 2 | 51 | 0.3% | 6666–12639 |
| `copy_…` | 5 | 49 | 0.3% | 6353–13396 |
| `install_…` | 1 | 49 | 0.3% | 14481–14529 |
| `persist_…` | 3 | 47 | 0.2% | 11712–11760 |
| `record_…` | 1 | 46 | 0.2% | 10447–10492 |
| `show_…` | 4 | 46 | 0.2% | 3254–11795 |
| `external_…` | 2 | 44 | 0.2% | 8119–8198 |
| `extend_…` | 2 | 43 | 0.2% | 5272–5412 |
| `cancel_…` | 4 | 42 | 0.2% | 5874–11248 |
| `select_…` | 5 | 42 | 0.2% | 6388–13490 |
| `end_…` | 6 | 40 | 0.2% | 5296–12835 |
| `execute_…` | 1 | 39 | 0.2% | 8522–8560 |
| `rewrite_…` | 1 | 39 | 0.2% | 11389–11427 |
| `expected_…` | 1 | 38 | 0.2% | 4507–4544 |
| `default_…` | 1 | 37 | 0.2% | 6397–6433 |
| `detach_…` | 1 | 37 | 0.2% | 14820–14856 |
| `ordered_…` | 2 | 37 | 0.2% | 16081–16118 |
| `vault_…` | 4 | 36 | 0.2% | 3416–13340 |
| `reobserve_…` | 1 | 34 | 0.2% | 8157–8190 |
| `save_…` | 1 | 33 | 0.2% | 14038–14070 |
| `disable_…` | 1 | 32 | 0.2% | 14431–14462 |
| `jump_…` | 1 | 31 | 0.2% | 12577–12607 |
| `zoom_…` | 1 | 31 | 0.2% | 9244–9274 |
| `advance_…` | 2 | 30 | 0.2% | 6638–11236 |
| `tree_…` | 1 | 30 | 0.2% | 17224–17253 |
| `delete_…` | 2 | 29 | 0.2% | 7587–7861 |
| `history_…` | 1 | 29 | 0.2% | 19199–19227 |
| `keep_…` | 1 | 29 | 0.2% | 13975–14003 |
| `platform_…` | 1 | 29 | 0.2% | 5784–5812 |
| `live_…` | 1 | 28 | 0.1% | 10731–10758 |
| `reconcile_…` | 1 | 27 | 0.1% | 11550–11576 |
| `reorder_…` | 1 | 27 | 0.1% | 16180–16206 |
| `centred_…` | 1 | 26 | 0.1% | 9772–9797 |
| `expand_…` | 1 | 26 | 0.1% | 14378–14403 |
| `markdown_…` | 1 | 24 | 0.1% | 13103–13126 |
| `display_…` | 3 | 22 | 0.1% | 8200–8236 |
| `release_…` | 2 | 22 | 0.1% | 7376–7488 |
| `clear_…` | 2 | 21 | 0.1% | 7598–9083 |
| `current_…` | 2 | 21 | 0.1% | 7975–10773 |
| `document_…` | 2 | 20 | 0.1% | 8206–14802 |
| `adjust_…` | 1 | 19 | 0.1% | 20991–21009 |
| `schedule_…` | 2 | 18 | 0.1% | 14139–14228 |
| `settle_…` | 1 | 18 | 0.1% | 10506–10523 |
| `managed_…` | 1 | 17 | 0.1% | 14922–14938 |
| `accept_…` | 1 | 15 | 0.1% | 8052–8066 |
| `cycle_…` | 1 | 15 | 0.1% | 13854–13868 |
| `flat_…` | 1 | 14 | 0.1% | 14598–14611 |
| `normalized_…` | 2 | 14 | 0.1% | 6997–7194 |
| `keystroke_…` | 1 | 13 | 0.1% | 9393–9405 |
| `reset_…` | 2 | 13 | 0.1% | 3249–9433 |
| `mark_…` | 2 | 12 | 0.1% | 14148–14232 |
| `invalidate_…` | 1 | 11 | 0.1% | 8025–8035 |
| `tab_…` | 1 | 11 | 0.1% | 16237–16247 |
| `formatting_…` | 1 | 10 | 0.1% | 13092–13101 |
| `is_…` | 1 | 10 | 0.1% | 8108–8117 |
| `leave_…` | 1 | 10 | 0.1% | 8511–8520 |
| `context_…` | 1 | 9 | 0.0% | 13886–13894 |
| `prune_…` | 1 | 9 | 0.0% | 14106–14114 |
| `step_…` | 1 | 9 | 0.0% | 9276–9284 |
| `font_…` | 1 | 8 | 0.0% | 20982–20989 |
| `file_…` | 1 | 7 | 0.0% | 3375–3381 |
| `caret_…` | 1 | 6 | 0.0% | 9085–9090 |
| `activity_…` | 1 | 5 | 0.0% | 16120–16124 |
| `stop_…` | 1 | 3 | 0.0% | 5389–5391 |

<a id="f0-docs"></a>

### Documentation coverage

244 / 786 (31.0%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 1 | 0 | 0.0% | 0 |
| method | 541 | 167 | 30.9% | 1165 |
| struct | 47 | 11 | 23.4% | 61 |
| enum | 15 | 3 | 20.0% | 17 |
| type alias | 3 | 3 | 100.0% | 14 |
| impl | 12 | 0 | 0.0% | 0 |
| trait impl | 5 | 0 | 0.0% | 0 |
| const | 130 | 60 | 46.2% | 286 |
| mod | 32 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 3 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 1988–2447 | pub | struct | `WorkspaceWindow` | — |
| 2480–2927 | pub | method | `new` | `impl WorkspaceWindow` |
| 23826–23826 | pub(crate) | mod | `text_utf16` | — |

**Undocumented methods of `impl WorkspaceWindow`** — 332 of 494 methods

<details><summary>Show</summary>

| Lines | Len | Name |
|---|---:|---|
| 2480–2927 | 448 | `new` |
| 2929–3247 | 319 | `tick` |
| 3249–3252 | 4 | `reset_caret_blink` |
| 3254–3259 | 6 | `show_notice` |
| 3536–3994 | 459 | `apply_event` |
| 3996–4068 | 73 | `apply_reconciled_vault` |
| 4070–4086 | 17 | `request_external_observation` |
| 4113–4161 | 49 | `reload_document_preserving_view` |
| 4163–4197 | 35 | `revalidate_loaded_documents_from_hints` |
| 4199–4292 | 94 | `handle_external_deltas` |
| 4294–4505 | 212 | `reindex_vault_deltas` |
| 4507–4544 | 38 | `expected_search_index_files` |
| 4546–4774 | 229 | `maybe_reconcile_index_health` |
| 4776–4811 | 36 | `ensure_note_loaded` |
| 4813–4863 | 51 | `navigate_to_file` |
| 4865–4868 | 4 | `spawn_open_note` |
| 4870–4882 | 13 | `open_empty_tab` |
| 4884–4915 | 32 | `activate_tab_flow` |
| 4917–4955 | 39 | `navigate_history` |
| 4957–4988 | 32 | `capture_active_view_state` |
| 4990–5043 | 54 | `capture_live_view_state_if_changed` |
| 5045–5093 | 49 | `restore_active_view_state` |
| 5095–5125 | 31 | `on_tree_click` |
| 5127–5140 | 14 | `toggle_tree_folder` |
| 5142–5157 | 16 | `on_tree_double_click` |
| 5159–5190 | 32 | `toggle_task_checkbox_at` |
| 5192–5231 | 40 | `begin_editor_selection` |
| 5233–5270 | 38 | `begin_editor_click_selection` |
| 5272–5294 | 23 | `extend_editor_selection` |
| 5296–5299 | 4 | `end_editor_selection` |
| 5389–5391 | 3 | `stop_editor_drag_autoscroll` |
| 5414–5752 | 339 | `on_key_down` |
| 5754–5773 | 20 | `editor_accepts_platform_input` |
| 5775–5782 | 8 | `finish_ime_composition` |
| 5784–5812 | 29 | `platform_edit_applied` |
| 5833–5850 | 18 | `sync_reveal_to_active_cursor` |
| 5852–5872 | 21 | `queue_active_caret_reveal_after_layout` |
| 5874–5881 | 8 | `cancel_pending_caret_reveal` |
| 5883–5922 | 40 | `active_caret_is_far_offscreen` |
| 5924–5968 | 45 | `animate_far_offscreen_enter_to_caret` |

</details>

_Showing 40 of 332 — raise `--max-rows` for the rest._

<a id="f0-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

| Lines | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- |
| 693–693 | use | `landing::LandingWindow` | — | — |
| 850–850 | use | `settings::SettingsWindow` | — | — |
| 1988–2447 | struct | `WorkspaceWindow` | `struct WorkspaceWindow` | — |
| 2480–2927 | method | `new` | `pub fn new(init: WorkspaceInit, app: AppModel, window: &mut Window, cx: &mut Context<Self>) -> Self` | — |

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 16249–16274 | pub(super) | method | `set_tab_drag_hover` | `pub(super) fn set_tab_drag_hover(&mut self, tab_id: TabId, hovered: bool) -> bool` |
| 23826–23826 | pub(crate) | mod | `text_utf16` | — |

<a id="f0-imports"></a>

### Imports

30 `use` declaration(s) expanding to 383 imported path(s), from 29 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `async_channel` | external | 2 | 81–81 |
| `caption` | external | 1 | 320–320 |
| `chrome_helpers` | external | 1 | 381–381 |
| `crate` | internal | 159 | 1–4 |
| `editor_page_math` | external | 1 | 634–634 |
| `editor_pointer` | external | 1 | 23824–23824 |
| `editor_render` | external | 1 | 22784–22784 |
| `editor_scroll` | external | 1 | 23840–23840 |
| `editor_shaping` | external | 1 | 1305–1305 |
| `external_flat` | external | 1 | 673–673 |
| `find_helpers` | external | 1 | 23821–23821 |
| `fmt` | external | 1 | 670–670 |
| `gpui` | external | 58 | 82–82 |
| `inkvault_core` | external | 114 | 92–92 |
| `inkvault_search_index` | external | 12 | 139–139 |
| `landing` | external | 1 | 693–693 |
| `lifecycle_helpers` | external | 1 | 23887–23887 |
| `overlays` | external | 1 | 765–765 |
| `read_aloud_helpers` | external | 1 | 23846–23846 |
| `rename_helpers` | external | 1 | 23830–23830 |
| `search_helpers` | external | 1 | 631–631 |
| `settings` | external | 1 | 850–850 |
| `shell_policy` | external | 1 | 2477–2477 |
| `std` | std | 15 | 144–144 |
| `table_layout` | external | 1 | 22781–22781 |
| `text_measure` | external | 1 | 690–690 |
| `text_utf16` | external | 1 | 23827–23827 |
| `ui_scale` | external | 1 | 23843–23843 |
| `vault_paths` | external | 1 | 23890–23890 |

<details><summary>Every imported path</summary>

**`async_channel`** — external

- L81 — `async_channel::Receiver`
- L81 — `async_channel::Sender`

**`caption`** — external

- L320 — `caption::*`

**`chrome_helpers`** — external

- L381 — `chrome_helpers::*`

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
- L4 — `crate::models::SpellingState`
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
- L4 — `crate::spellcheck::SpellcheckRequest`
- L4 — `crate::spellcheck::SpellcheckResult`
- L4 — `crate::spellcheck::SpellcheckWorker`
- L4 — `crate::spelling::SpellingWorker`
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

**`editor_page_math`** — external

- L634 — `editor_page_math::*`

**`editor_pointer`** — external

- L23824 — `editor_pointer::*`

**`editor_render`** — external

- L22784 — `editor_render::*`

**`editor_scroll`** — external

- L23840 — `editor_scroll::*`

**`editor_shaping`** — external

- L1305 — `editor_shaping::*`

**`external_flat`** — external

- L673 — `external_flat::*`

**`find_helpers`** — external

- L23821 — `find_helpers::*`

**`fmt`** — external

- L670 — `fmt::*`

**`gpui`** — external

- L82 — `gpui::AnyElement`
- L82 — `gpui::AnyWindowHandle`
- L82 — `gpui::App`
- L82 — `gpui::AppContext`
- L82 — `gpui::BorderStyle`
- L82 — `gpui::Bounds`
- L82 — `gpui::ClipboardItem`
- L82 — `gpui::Context`
- L82 — `gpui::Corners`
- L82 — `gpui::CursorStyle`
- L82 — `gpui::DefiniteLength`
- L82 — `gpui::Edges`
- L82 — `gpui::ElementInputHandler`
- L82 — `gpui::Entity`
- L82 — `gpui::EntityInputHandler`
- L82 — `gpui::FocusHandle`
- L82 — `gpui::Focusable`
- L82 — `gpui::FontWeight`
- L82 — `gpui::HighlightStyle`
- L82 — `gpui::Hsla`
- L82 — `gpui::KeyDownEvent`
- L82 — `gpui::ListAlignment`
- L82 — `gpui::ListOffset`
- L82 — `gpui::ListScrollEvent`
- L82 — `gpui::ListState`
- L82 — `gpui::MouseButton`
- L82 — `gpui::MouseDownEvent`
- L82 — `gpui::MouseMoveEvent`
- L82 — `gpui::MouseUpEvent`
- L82 — `gpui::Pixels`
- L82 — `gpui::Point`
- L82 — `gpui::Render`
- L82 — `gpui::Rgba`
- L82 — `gpui::ScrollWheelEvent`
- L82 — `gpui::ShapedLine`
- L82 — `gpui::SharedString`
- L82 — `gpui::StatefulInteractiveElement`
- L82 — `gpui::StyledText`
- L82 — `gpui::TextAlign`
- L82 — `gpui::TextLayout`
- L82 — `gpui::TextRun`
- L82 — `gpui::Timer`
- L82 — `gpui::UTF16Selection`
- L82 — `gpui::WeakEntity`
- L82 — `gpui::Window`
- L82 — `gpui::WindowControlArea`
- L82 — `gpui::canvas`
- L82 — `gpui::div`
- L82 — `gpui::fill`
- L82 — `gpui::font`
- L82 — `gpui::img`
- L82 — `gpui::list`
- L82 — `gpui::outline`
- L82 — `gpui::prelude::*`
- L82 — `gpui::px`
- L82 — `gpui::relative`
- L82 — `gpui::rems`
- L82 — `gpui::size`

**`inkvault_core`** — external

- L92 — `inkvault_core::DocumentId`
- L92 — `inkvault_core::FileId`
- L92 — `inkvault_core::Revision`
- L92 — `inkvault_core::SourceOffset`
- L92 — `inkvault_core::Utf16Offset`
- L92 — `inkvault_core::VaultRelativePath`
- L92 — `inkvault_core::display_map::CodeBlockPart`
- L92 — `inkvault_core::display_map::DisplayMap`
- L92 — `inkvault_core::display_map::MarkdownTableAlignment`
- L92 — `inkvault_core::display_map::MarkdownTableColumns`
- L92 — `inkvault_core::display_map::MarkdownTableRowKind`
- L92 — `inkvault_core::display_map::VisualBlock`
- L92 — `inkvault_core::display_map::distribute_table_column_widths`
- L92 — `inkvault_core::display_map::inline_reveal_spans_at`
- L92 — `inkvault_core::display_map::visible_byte_to_source`
- L92 — `inkvault_core::document::CoordinateMapper`
- L92 — `inkvault_core::document::Document`
- L92 — `inkvault_core::document::EditOutcome`
- L92 — `inkvault_core::document::EditorAdapter`
- L92 — `inkvault_core::document::SourceTextEdit`
- L92 — `inkvault_core::document::encode_utf8`
- L92 — `inkvault_core::document::load_note_file`
- L92 — `inkvault_core::external_workspace::DocumentLanguage`
- L92 — `inkvault_core::external_workspace::ExternalEntry`
- L92 — `inkvault_core::external_workspace::ExternalFileStatus`
- L92 — `inkvault_core::external_workspace::ExternalWorkspaceSession`
- L92 — `inkvault_core::external_workspace::create_unsourced_mirror_entry`
- L92 — `inkvault_core::external_workspace::discard_external_entry`
- L92 — `inkvault_core::external_workspace::display_name_from_source`
- L92 — `inkvault_core::external_workspace::export_external_entry`
- L92 — `inkvault_core::external_workspace::export_external_entry_to`
- L92 — `inkvault_core::external_workspace::external_workspace_root`
- L92 — `inkvault_core::external_workspace::prepare_external_workspace`
- L92 — `inkvault_core::external_workspace::remove_external_entry_if_safe`
- L92 — `inkvault_core::external_workspace::reobserve_external_existence`
- L92 — `inkvault_core::external_workspace::save_external_session`
- L92 — `inkvault_core::links::LinkResolution`
- L92 — `inkvault_core::links::external_link_at`
- L92 — `inkvault_core::links::internal_link_at`
- L92 — `inkvault_core::links::resolve_wikilink`
- L92 — `inkvault_core::markdown::OutlineHeading`
- L92 — `inkvault_core::markdown::active_outline_index`
- L92 — `inkvault_core::markdown::source_line_index_at`
- L92 — `inkvault_core::quick_open::PathItem`
- L92 — `inkvault_core::quick_open::PathItemKind`
- L92 — `inkvault_core::save::ConflictObservation`
- L92 — `inkvault_core::save::ConflictToken`
- L92 — `inkvault_core::save::ContentFingerprint`
- L92 — `inkvault_core::save::SaveBase`
- L92 — `inkvault_core::save::SaveFailure`
- L92 — `inkvault_core::save::SaveIntent`
- L92 — `inkvault_core::save::SaveRequest`
- L92 — `inkvault_core::save::SaveResult`
- L92 — `inkvault_core::save::SaveState`
- L92 — `inkvault_core::save::SaveWorker`
- L92 — `inkvault_core::save::worker::write_copy_atomic`
- L92 — `inkvault_core::session::AppSettings`
- L92 — `inkvault_core::session::DEFAULT_CODE_FONT_FAMILY`
- L92 — `inkvault_core::session::DEFAULT_EDITOR_FONT_FAMILY`
- L92 — `inkvault_core::session::DEFAULT_EDITOR_FONT_SIZE`
- L92 — `inkvault_core::session::DEFAULT_TREE_FONT_FAMILY`
- L92 — `inkvault_core::session::DEFAULT_TREE_FONT_SIZE`
- L92 — `inkvault_core::session::DEFAULT_UI_FONT_FAMILY`
- L92 — `inkvault_core::session::DEFAULT_UI_FONT_SIZE`
- L92 — `inkvault_core::session::MINIMAP_WIDTH_MAX`
- L92 — `inkvault_core::session::MINIMAP_WIDTH_MIN`
- L92 — `inkvault_core::session::MINIMAP_WIDTH_STEP`
- L92 — `inkvault_core::session::MinimapMode`
- L92 — `inkvault_core::session::RightPaneMode`
- L92 — `inkvault_core::session::SIDEBAR_DEFAULT_WIDTH`
- L92 — `inkvault_core::session::SIDEBAR_MAX_WIDTH`
- L92 — `inkvault_core::session::SIDEBAR_MIN_WIDTH`
- L92 — `inkvault_core::session::SettingsSectionPreference`
- L92 — `inkvault_core::session::ThemeModePreference`
- L92 — `inkvault_core::session::ThemeSelection`
- L92 — `inkvault_core::session::TreeSortMode`
- L92 — `inkvault_core::session::UI_ZOOM_MAX`
- L92 — `inkvault_core::session::UI_ZOOM_MIN`
- L92 — `inkvault_core::session::VaultSession`
- L92 — `inkvault_core::session::next_read_aloud_style`
- L92 — `inkvault_core::session::read_aloud_style_label`
- L92 — `inkvault_core::session::save_settings`
- L92 — `inkvault_core::session::save_vault_session`
- L92 — `inkvault_core::shell::EffectiveShell`
- L92 — `inkvault_core::shell::PersistedShellProfile`
- L92 — `inkvault_core::shell::PrefValue`
- L92 — `inkvault_core::shell::ShellInput`
- L92 — `inkvault_core::shell::ShellKey`
- L92 — `inkvault_core::shell::ShellProfile`
- L92 — `inkvault_core::shell::ShellSoftOverrides`
- L92 — `inkvault_core::shell::SidebarSurface`
- L92 — `inkvault_core::shell::resolve`
- L92 — `inkvault_core::speech::SpeechChunkPolicy`
- L92 — `inkvault_core::speech::build_speech_plan_with_policy`
- L92 — `inkvault_core::vault::TreeLabelColor`
- L92 — `inkvault_core::vault::VaultDecorations`
- L92 — `inkvault_core::vault::VaultDelta`
- L92 — `inkvault_core::vault::VaultMetadata`
- L92 — `inkvault_core::vault::VaultNode`
- L92 — `inkvault_core::vault::VaultNodeKind`
- L92 — `inkvault_core::vault::VaultPresentationSettings`
- L92 — `inkvault_core::vault::VaultTreeSnapshot`
- L92 — `inkvault_core::vault::VaultWatcher`
- L92 — `inkvault_core::vault::create_folder`
- L92 — `inkvault_core::vault::create_note`
- L92 — `inkvault_core::vault::full_reconcile`
- L92 — `inkvault_core::vault::full_reconcile_after_rename`
- L92 — `inkvault_core::vault::move_to`
- L92 — `inkvault_core::vault::move_to_trash`
- L92 — `inkvault_core::vault::reconcile_snapshot_after_known_rename`
- L92 — `inkvault_core::vault::rename`
- L92 — `inkvault_core::vault::save_metadata`
- L92 — `inkvault_core::vault::save_vault_decorations`
- L92 — `inkvault_core::vault::validate_rename_stem`

**`inkvault_search_index`** — external

- L139 — `inkvault_search_index::IndexCommand`
- L139 — `inkvault_search_index::IndexDocument`
- L139 — `inkvault_search_index::IndexExpectedDocument`
- L139 — `inkvault_search_index::IndexWriter`
- L139 — `inkvault_search_index::QueryInterpretationKind`
- L139 — `inkvault_search_index::SearchRequest`
- L139 — `inkvault_search_index::SearchScope`
- L139 — `inkvault_search_index::SearchWorker`
- L139 — `inkvault_search_index::SearchWorkerResult`
- L139 — `inkvault_search_index::keyboard_layout_alternative`
- L139 — `inkvault_search_index::query::locate_current_match`
- L139 — `inkvault_search_index::title_from_source`

**`landing`** — external

- L693 — `landing::LandingWindow`

**`lifecycle_helpers`** — external

- L23887 — `lifecycle_helpers::*`

**`overlays`** — external

- L765 — `overlays::*`

**`read_aloud_helpers`** — external

- L23846 — `read_aloud_helpers::*`

**`rename_helpers`** — external

- L23830 — `rename_helpers::*`

**`search_helpers`** — external

- L631 — `search_helpers::*`

**`settings`** — external

- L850 — `settings::SettingsWindow`

**`shell_policy`** — external

- L2477 — `shell_policy::ShellNoticeDeduper`

**`std`** — std

- L144 — `std::cell::Cell`
- L144 — `std::cell::RefCell`
- L144 — `std::collections::BTreeSet`
- L144 — `std::collections::HashMap`
- L144 — `std::collections::HashSet`
- L144 — `std::collections::VecDeque`
- L144 — `std::ops::Range`
- L144 — `std::path::PathBuf`
- L144 — `std::rc::Rc`
- L144 — `std::sync::Arc`
- L144 — `std::thread`
- L144 — `std::time::Duration`
- L144 — `std::time::Instant`
- L144 — `std::time::SystemTime`
- L144 — `std::time::UNIX_EPOCH`

**`table_layout`** — external

- L22781 — `table_layout::*`

**`text_measure`** — external

- L690 — `text_measure::*`

**`text_utf16`** — external

- L23827 — `text_utf16::*`

**`ui_scale`** — external

- L23843 — `ui_scale::*`

**`vault_paths`** — external

- L23890 — `vault_paths::*`

</details>

<a id="f0-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

3 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 3 in production code.

| Line | Macro | Scope | In |
| --- | --- | --- | --- |
| 6740 | `unreachable!` | production | `impl WorkspaceWindow::spawn_file_operation` |
| 8545 | `unreachable!` | production | `impl WorkspaceWindow::execute_spotlight_command` |
| 8780 | `unreachable!` | production | `impl WorkspaceWindow::maybe_dispatch_search` |

<a id="f0-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 786 | 3.3% |
| Comment | 3318 | 13.9% |
| Code | 19795 | 82.8% |
| Total | 23899 | 100% |

- Inside a top-level item (attributes and doc comments included): **23718** (99.2%)
- Outside every top-level item: **181** — 148 blank, 33 comment, 0 code

**`//` comments directly above an item** — 9 block(s). Only `///` becomes a doc
attribute, so the AST does not see these and a tool that moves the item will leave them
behind. They are the item's de-facto doc comment.

| Lines | Above | Comment |
|---|---|---|
| 160–163 | `CARET_REVEAL_PRECISE_FRAMES` | // Follow-up frames allowed for the pixel-accurate caret reveal that finishes an edit-driven scroll. |
| 171–175 | `EXTERNAL_EXISTENCE_POLL_INTERVAL` | // How often the managed Temporary-files workspace re-checks that its mirrors and their external |
| 177–180 | `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` | // The floor for the same check when it is triggered by the window becoming active. Activation is the |
| 185–190 | `SIDEBAR_RESIZE_GRAB_WIDTH` | // The sidebar's resize grab band. The visible affordance is the 1px sidebar border, but a 1px hit |
| 399–402 | `EDITOR_DRAG_AUTOSCROLL_BAND` | // Drag-selection edge autoscroll. The band is measured inward from the editor viewport edge: a |
| 406–408 | `EDITOR_LIST_OVERDRAW_PX` | // Roughly three editor rows on either side absorb wheel bursts without shaping an extra |
| 410–412 | `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | // Prepared rows are lightweight projection-derived data. Keeping more than the old 512-row |
| 2468–2469 | `spelling` | // The spelling & autocorrect slice. Inherent methods resolve by type, not by module path, so the |
| 2474–2475 | `shell_policy` | // The shell-profile policy adapter. Its inherent methods resolve by type, so nothing needs to be |

<a id="f0-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Extract from `impl WorkspaceWindow`.** 494 methods over 19746 lines (82.6% of the file) at 2479–22224. This single block is the largest thing in the file; splitting it is the whole refactor.

2. **The file is too big to navigate.** 23899 lines, 275 top-level items, 816 items in total. Every edit pays the cost of reading around it. The clusters and prefix regions below say where the seams are.

3. **`impl Render for EditorSurface::render` is 772 lines** (22787–23558) with 31 branches. Long and branchy: the body is doing several jobs at once.

4. **`impl WorkspaceWindow::render_settings_content` is 767 lines** (21314–22080) with 19 branches. Long and branchy: the body is doing several jobs at once.

5. **`impl WorkspaceWindow::render_tree` is 523 lines** (15053–15575) with 28 branches. Long and branchy: the body is doing several jobs at once.

6. **`impl WorkspaceWindow::render_flat_files` is 503 lines** (15577–16079) with 18 branches. Long and branchy: the body is doing several jobs at once.

7. **`impl WorkspaceWindow::render_spotlight` is 483 lines** (20226–20708) with 41 branches. Long and branchy: the body is doing several jobs at once.

8. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

9. **3 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f0-docs)

10. **`show_notice` is called from 37 places in this file.** It is an interface whether or not it looks like one — changing its signature touches all of them.

11. **`impl WorkspaceWindow::render_tree` nests 11 deep** (15053–15575). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

12. **`impl WorkspaceWindow::render_flat_files` nests 10 deep** (15577–16079). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

13. **`impl WorkspaceWindow::render_tabbar` nests 10 deep** (18730–18994). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

14. **`impl WorkspaceWindow::apply_event` has 58 branches** (3536–3994). The number of paths through it is what a test has to cover.

15. **`impl WorkspaceWindow::on_key_down` has 53 branches** (5414–5752). The number of paths through it is what a test has to cover.

16. **`impl WorkspaceWindow::tick` has 43 branches** (2929–3247). The number of paths through it is what a test has to cover.

17. **7 name(s) are defined more than once in this file.** Every call-graph edge to them is ambiguous; they are also the first thing a reader stumbles on when searching for a name.

18. **Fewer than half of the documentable items are documented** (244 / 786). In a file this size the doc comment is the only thing that survives a move.

19. **33 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

20. **13 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

21. **3 panic-capable site(s)** (`panic!`, `assert*`, `unreachable!`).

<a id="f0-index"></a>

### Index A–Z

Every item, alphabetically. 816 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `ACTIVITY_RAIL_DRAG_THRESHOLD_PX` | const | 269–269 | 1 | — | — |
| `ACTIVITY_RAIL_INLINE_PLUGIN_MODES` | const | 364–364 | 1 | — | — |
| `ACTIVITY_RAIL_OVERFLOW_COLUMNS` | const | 366–371 | 6 | — | — |
| `ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER` | const | 276–282 | 7 | — | — |
| `AUTOSAVE_DELAY` | const | 156–156 | 1 | — | — |
| `ActivityRailDragState` | struct | 930–935 | 6 | — | — |
| `ActivityRailItem` | struct | 924–928 | 5 | — | — |
| `ActivityRailPluginEntry` | type alias | 373–378 | 6 | — | — |
| `ActivityRailSection` | enum | 918–922 | 5 | — | — |
| `BASE_REM_SIZE` | const | 466–466 | 1 | — | — |
| `CARET_BLINK` | const | 159–159 | 1 | — | — |
| `CARET_ENTER_SCROLL_FRAME` | const | 166–166 | 1 | — | — |
| `CARET_ENTER_SCROLL_FRAMES` | const | 165–165 | 1 | — | — |
| `CARET_REVEAL_PRECISE_FRAMES` | const | 164–164 | 1 | — | — |
| `CODE_COPY_CONFIRMATION_TTL` | const | 1957–1958 | 2 | — | — |
| `CODE_COPY_CONTROL_MIN_WIDTH` | const | 1960–1965 | 6 | — | — |
| `CachedExclusions` | type alias | 1984–1986 | 3 | — | — |
| `CodeCopyConfirmation` | struct | 1944–1955 | 12 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_BAND` | const | 403–403 | 1 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_MAX_STEP` | const | 404–404 | 1 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_TICK` | const | 405–405 | 1 | — | — |
| `EDITOR_FONT_SIZE_MAX` | const | 473–473 | 1 | — | — |
| `EDITOR_FONT_SIZE_MIN` | const | 470–472 | 3 | — | — |
| `EDITOR_FONT_SIZE_STEP` | const | 468–469 | 2 | — | — |
| `EDITOR_LIST_OVERDRAW_PX` | const | 409–409 | 1 | — | — |
| `EDITOR_NUMBER_SHAPE_CACHE_LIMIT` | const | 415–415 | 1 | — | — |
| `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | const | 413–413 | 1 | — | — |
| `EDITOR_SCROLL_FALLBACK_ROW_HEIGHT` | const | 398–398 | 1 | — | — |
| `EDITOR_SCROLL_TWEEN_FRAME` | const | 447–447 | 1 | — | — |
| `EDITOR_SCROLL_TWEEN_FRAMES` | const | 437–446 | 10 | — | — |
| `EDITOR_SHAPED_LINE_CACHE_LIMIT` | const | 414–414 | 1 | — | — |
| `EDITOR_TABLE_METRICS_CACHE_LIMIT` | const | 416–418 | 3 | — | — |
| `EDITOR_TOOLBAR_CONTROL_GAP` | const | 294–294 | 1 | — | — |
| `EDITOR_TOOLBAR_HORIZONTAL_PADDING` | const | 283–283 | 1 | — | — |
| `EVENT_PUMP` | const | 155–155 | 1 | — | — |
| `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` | const | 181–181 | 1 | — | — |
| `EXTERNAL_EXISTENCE_POLL_INTERVAL` | const | 176–176 | 1 | — | — |
| `EditorBlockLayout` | struct | 1285–1296 | 12 | — | — |
| `EditorDragAutoscroll` | struct | 1333–1344 | 12 | — | — |
| `EditorFontMetricsCache` | struct | 1398–1404 | 7 | — | — |
| `EditorNumberShapeCache` | struct | 1457–1462 | 6 | — | — |
| `EditorNumberShapeCacheEntry` | struct | 1452–1455 | 4 | — | — |
| `EditorNumberShapeKey` | struct | 1445–1450 | 6 | — | — |
| `EditorPageTurn` | enum | 1925–1942 | 18 | — | — |
| `EditorPointerCellLayout` | struct | 1324–1331 | 8 | — | — |
| `EditorPointerRowLayout` | struct | 1307–1322 | 16 | — | — |
| `EditorPositionAuthority` | enum | 23862–23884 | 23 | — | — |
| `EditorPreparedBlockCache` | struct | 1420–1425 | 6 | — | — |
| `EditorPreparedBlockCacheEntry` | struct | 1415–1418 | 4 | — | — |
| `EditorPreparedBlockKey` | struct | 1406–1413 | 8 | — | — |
| `EditorScrollRequest` | struct | 1889–1923 | 35 | — | — |
| `EditorScrollbarFrameUnits` | struct | 23848–23860 | 13 | — | — |
| `EditorShapedLineCache` | struct | 1438–1443 | 6 | — | — |
| `EditorShapedLineCacheEntry` | struct | 1433–1436 | 4 | — | — |
| `EditorShapedLineKey` | struct | 1427–1431 | 5 | — | — |
| `EditorShapedLineLayout` | struct | 1014–1019 | 6 | — | — |
| `EditorSurface` | struct | 1742–1754 | 13 | — | — |
| `EditorTableMetrics` | struct | 1464–1469 | 6 | — | — |
| `EditorTableMetricsCache` | struct | 1477–1487 | 11 | — | — |
| `EditorTableMetricsEntry` | struct | 1471–1475 | 5 | — | — |
| `EditorTextLayout` | enum | 1021–1025 | 5 | — | — |
| `EditorTypographySignature` | struct | 1733–1740 | 8 | — | — |
| `ExpectedSelfRename` | struct | 715–720 | 6 | — | — |
| `FIND_BAR_ACTION_WIDTH` | const | 519–523 | 5 | — | — |
| `FIND_BAR_ALL_WIDTH` | const | 550–555 | 6 | — | — |
| `FIND_BAR_COLUMNS` | const | 526–548 | 23 | — | — |
| `FIND_BAR_CONTROL_SIZE` | const | 500–504 | 5 | — | — |
| `FIND_BAR_EDGE_INSET` | const | 490–491 | 2 | — | — |
| `FIND_BAR_FIELD_COLUMN` | const | 524–525 | 2 | — | — |
| `FIND_BAR_GAP` | const | 514–515 | 2 | — | — |
| `FIND_BAR_MIN_WIDTH` | const | 485–489 | 5 | — | — |
| `FIND_BAR_OPTIONS_WIDTH` | const | 507–513 | 7 | — | — |
| `FIND_BAR_OPTION_GAP` | const | 516–518 | 3 | — | — |
| `FIND_BAR_OPTION_SIZE` | const | 505–506 | 2 | — | — |
| `FIND_BAR_STANDARD_WIDTH` | const | 478–484 | 7 | — | — |
| `FIND_BAR_WIDEN_STRIP_WIDTH` | const | 492–499 | 8 | — | — |
| `FIND_COUNT_ALPHA` | const | 574–579 | 6 | — | — |
| `FIND_COUNT_EMPTY_ALPHA` | const | 580–580 | 1 | — | — |
| `FIND_COUNT_PENDING_LABEL` | const | 599–605 | 7 | — | — |
| `FIND_END_OF_MATCHES_NOTICE` | const | 592–597 | 6 | — | — |
| `FIND_EVENT_ALPHA` | const | 581–581 | 1 | — | — |
| `FIND_EVENT_FADE` | const | 567–572 | 6 | — | — |
| `FIND_EVENT_TTL` | const | 564–565 | 2 | — | — |
| `FIND_FIELD_FONT_BASE` | const | 474–476 | 3 | — | — |
| `FIND_MATCH_CORNER_RADIUS` | const | 616–621 | 6 | — | — |
| `FIND_MATCH_OUTLINE_WIDTH` | const | 611–615 | 5 | — | — |
| `FIND_NO_MORE_ABOVE` | const | 609–609 | 1 | — | — |
| `FIND_NO_MORE_BELOW` | const | 606–608 | 3 | — | — |
| `FIND_REGEX_METACHARACTERS` | const | 583–590 | 8 | — | — |
| `FIND_START_OF_MATCHES_NOTICE` | const | 598–598 | 1 | — | — |
| `FLAT_PREVIEW_CACHE_MAX` | const | 249–254 | 6 | — | — |
| `FLAT_PREVIEW_WINDOW_AHEAD` | const | 242–247 | 6 | — | — |
| `FLAT_PREVIEW_WINDOW_BACK` | const | 235–240 | 6 | — | — |
| `FLAT_ROW_PREVIEW_MAX_CHARS` | const | 226–233 | 8 | — | — |
| `FLAT_TWO_LINE_LINE_HEIGHT` | const | 256–257 | 2 | — | — |
| `FLAT_TWO_LINE_PREVIEW_SCALE` | const | 259–261 | 3 | — | — |
| `FileOperationKind` | enum | 962–980 | 19 | — | — |
| `FlatPreviewEntry` | struct | 675–687 | 13 | — | — |
| `FontSettingTarget` | enum | 830–836 | 7 | — | — |
| `GIT_CHANGES_REFRESH_INTERVAL` | const | 427–427 | 1 | — | — |
| `GIT_CHANGE_ROW_HEIGHT` | const | 208–213 | 6 | — | — |
| `GIT_HISTORY_LIMIT` | const | 428–428 | 1 | — | — |
| `GIT_HISTORY_POPUP_GAP` | const | 397–397 | 1 | — | — |
| `GIT_STATUS_DELAY` | const | 426–426 | 1 | — | — |
| `GitRenameInFlight` | struct | 756–762 | 7 | — | — |
| `INDEX_HEALTH_RECHECK_DELAY` | const | 170–170 | 1 | — | — |
| `INLINE_TITLE_BOTTOM_PADDING` | const | 265–267 | 3 | — | — |
| `INLINE_TITLE_FONT_SCALE` | const | 263–263 | 1 | — | — |
| `INLINE_TITLE_ROW_HEIGHT` | const | 264–264 | 1 | — | — |
| `LIVE_VIEW_STATE_CAPTURE_INTERVAL` | const | 168–168 | 1 | — | — |
| `LinkDestination` | enum | 2449–2458 | 10 | — | — |
| `MAX_ACTIVITY_RAIL_PLUGIN_MODES` | const | 350–363 | 14 | — | — |
| `MINIMAP_AUTO_LINE_THRESHOLD` | const | 431–431 | 1 | — | — |
| `MINIMAP_DRAG_THRESHOLD_PX` | const | 434–434 | 1 | — | — |
| `MINIMAP_RETRY_DELAY` | const | 430–430 | 1 | — | — |
| `MINIMAP_UPDATE_DELAY` | const | 429–429 | 1 | — | — |
| `MINIMAP_WHEEL_LINE_PX` | const | 432–432 | 1 | — | — |
| `MINIMAP_WHEEL_SCROLL_MULTIPLIER` | const | 433–433 | 1 | — | — |
| `MinimapPointerGesture` | struct | 888–895 | 8 | — | — |
| `NORMAL_TOPBAR_HEIGHT` | const | 295–302 | 8 | — | — |
| `NavigationDisposition` | enum | 767–771 | 5 | — | — |
| `PAGE_SCROLL_HISTORY_LIMIT` | const | 463–465 | 3 | — | — |
| `PAGE_SCROLL_OVERLAP_LINES` | const | 448–462 | 15 | — | — |
| `PendingEditorBlockLayout` | struct | 1346–1358 | 13 | — | — |
| `PendingFileOperation` | struct | 1002–1006 | 5 | — | — |
| `PendingGitRenameDecision` | struct | 743–754 | 12 | — | — |
| `PendingReadAloudDocumentChange` | struct | 1881–1887 | 7 | — | — |
| `PendingRenamePreview` | struct | 722–741 | 20 | — | — |
| `PendingTransformPreview` | struct | 1372–1378 | 7 | — | — |
| `PendingTtsAction` | enum | 1872–1879 | 8 | — | — |
| `PendingTtsConsent` | struct | 1866–1870 | 5 | — | — |
| `PendingVaultSwitch` | struct | 1008–1012 | 5 | — | — |
| `PluginCommandChoice` | struct | 1380–1384 | 5 | — | — |
| `PluginCommandPicker` | struct | 1386–1396 | 11 | — | — |
| `QueuedTtsRender` | struct | 1859–1864 | 6 | — | — |
| `RAIL_BUTTON_SIZE` | const | 331–336 | 6 | — | — |
| `RAIL_HORIZONTAL_PADDING` | const | 339–339 | 1 | — | — |
| `RAIL_ICON_SIZE` | const | 337–337 | 1 | — | — |
| `RAIL_ITEM_GAP` | const | 338–338 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_ALPHA` | const | 348–348 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_HEIGHT` | const | 347–347 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_WIDTH` | const | 341–346 | 6 | — | — |
| `RenameEdit` | struct | 702–713 | 12 | — | — |
| `RenameSurface` | enum | 695–700 | 6 | — | — |
| `RenameWordClass` | enum | 23832–23837 | 6 | — | — |
| `ReplaceUndoReveal` | struct | 1967–1982 | 16 | — | — |
| `SCROLLBAR_INSET` | const | 182–182 | 1 | — | — |
| `SCROLLBAR_MIN_THUMB` | const | 184–184 | 1 | — | — |
| `SCROLLBAR_WIDTH` | const | 183–183 | 1 | — | — |
| `SCROLL_TO_TOP_FRAME` | const | 436–436 | 1 | — | — |
| `SCROLL_TO_TOP_FRAMES` | const | 435–435 | 1 | — | — |
| `SEARCH_DELAY` | const | 157–157 | 1 | — | — |
| `SEARCH_MIN_INDEXED_QUERY_CHARS` | const | 390–396 | 7 | — | — |
| `SESSION_WRITE_DELAY` | const | 167–167 | 1 | — | — |
| `SIDEBAR_FILTER_CLEAR_INSET` | const | 222–222 | 1 | — | — |
| `SIDEBAR_FILTER_CLEAR_RESERVE` | const | 223–224 | 2 | — | — |
| `SIDEBAR_FILTER_CLEAR_SIZE` | const | 215–221 | 7 | — | — |
| `SIDEBAR_FILTER_HEIGHT` | const | 195–206 | 12 | — | — |
| `SIDEBAR_FILTER_INPUT_HEIGHT` | const | 214–214 | 1 | — | — |
| `SIDEBAR_RESIZE_GRAB_GROUP` | const | 193–193 | 1 | — | — |
| `SIDEBAR_RESIZE_GRAB_OUTSIDE` | const | 192–192 | 1 | — | — |
| `SIDEBAR_RESIZE_GRAB_WIDTH` | const | 191–191 | 1 | — | — |
| `SIDEBAR_VIEW_STATE_CAPTURE_INTERVAL` | const | 169–169 | 1 | — | — |
| `SPINNER_GLYPH_STEP` | const | 636–642 | 7 | — | — |
| `SPOTLIGHT_CONTENT_DELAY` | const | 158–158 | 1 | — | — |
| `STATUS_BAR_HEIGHT` | const | 324–329 | 6 | — | — |
| `ScrollbarDrag` | struct | 882–886 | 5 | — | — |
| `ScrollbarKind` | enum | 868–880 | 13 | — | — |
| `SettingsSection` | enum | 773–784 | 12 | — | — |
| `SidebarFileView` | enum | 897–901 | 5 | — | — |
| `SidebarFilterState` | type alias | 953–960 | 8 | — | — |
| `SidebarPanelMode` | enum | 903–908 | 6 | — | — |
| `TABBAR_HEIGHT` | const | 322–322 | 1 | — | — |
| `TABLE_CELL_PADDING_X` | const | 419–420 | 2 | — | — |
| `TABLE_CELL_RULE_WIDTH` | const | 421–422 | 2 | — | — |
| `TABLE_ROW_EDGE_WIDTH` | const | 423–424 | 2 | — | — |
| `TAB_DRAG_THRESHOLD_PX` | const | 270–275 | 6 | — | — |
| `TAB_LABEL_TINT_ALPHA` | const | 654–666 | 13 | — | — |
| `TAB_LABEL_TINT_ALPHA_ACTIVE` | const | 667–667 | 1 | — | — |
| `TOOLTIP_PREVIEW_LINE_CHARS` | const | 623–628 | 6 | — | — |
| `TOPBAR_CONTROL_HEIGHT` | const | 292–292 | 1 | — | — |
| `TOPBAR_CONTROL_WIDTH` | const | 284–291 | 8 | — | — |
| `TOPBAR_ICON_SIZE` | const | 293–293 | 1 | — | — |
| `TOP_CHROME_COLLAPSED_WIDTH` | const | 383–388 | 6 | — | — |
| `TRANSFORM_PREVIEW_OVERDRAW_PX` | const | 425–425 | 1 | — | — |
| `TREE_DRAG_THRESHOLD_PX` | const | 268–268 | 1 | — | — |
| `TREE_LABEL_OPTIONS` | const | 644–652 | 9 | — | — |
| `TabDragState` | struct | 937–951 | 15 | — | — |
| `TreeDragState` | struct | 910–916 | 7 | — | — |
| `TreeProjectionCache` | struct | 1850–1857 | 8 | — | — |
| `UI_ZOOM_STEP` | const | 467–467 | 1 | — | — |
| `WINDOWS_CAPTION_BUTTON_WIDTH` | const | 303–310 | 8 | — | — |
| `WINDOWS_FLOATING_CAPTION_HEIGHT` | const | 311–317 | 7 | — | — |
| `WorkspaceWindow` | struct | 1988–2447 | 460 | pub | — |
| `_` | const | 557–562 | 6 | — | — |
| `accept_search_suggestion` | method | 8052–8066 | 15 | — | `impl WorkspaceWindow` |
| `activate_global_search` | method | 12946–12969 | 24 | — | `impl WorkspaceWindow` |
| `activate_outline_heading` | method | 17062–17099 | 38 | — | `impl WorkspaceWindow` |
| `activate_search_result_row` | method | 17980–17999 | 20 | — | `impl WorkspaceWindow` |
| `activate_search_selection` | method | 8562–8674 | 113 | — | `impl WorkspaceWindow` |
| `activate_tab_flow` | method | 4884–4915 | 32 | — | `impl WorkspaceWindow` |
| `active_caret_is_far_offscreen` | method | 5883–5922 | 40 | — | `impl WorkspaceWindow` |
| `active_document_file_name` | method | 3526–3534 | 9 | — | `impl WorkspaceWindow` |
| `active_filter_target` | method | 7389–7398 | 10 | — | `impl WorkspaceWindow` |
| `activity_rail_insertion_line_for` | method | 16120–16124 | 5 | — | `impl WorkspaceWindow` |
| `adjust_font_size` | method | 20991–21009 | 19 | — | `impl WorkspaceWindow` |
| `advance_pending_file_operation` | method | 6638–6652 | 15 | — | `impl WorkspaceWindow` |
| `advance_pending_vault_switch` | method | 11222–11236 | 15 | — | `impl WorkspaceWindow` |
| `animate_editor_scroll_to_progress` | method | 12733–12790 | 58 | — | `impl WorkspaceWindow` |
| `animate_far_offscreen_enter_to_caret` | method | 5924–5968 | 45 | — | `impl WorkspaceWindow` |
| `apply_deferred_session_dirty` | method | 14464–14479 | 16 | — | `impl WorkspaceWindow` |
| `apply_editor_font_preset` | method | 21028–21038 | 11 | — | `impl WorkspaceWindow` |
| `apply_event` | method | 3536–3994 | 459 | — | `impl WorkspaceWindow` |
| `apply_markdown_code_block` | method | 13203–13230 | 28 | — | `impl WorkspaceWindow` |
| `apply_markdown_heading` | method | 13179–13201 | 23 | — | `impl WorkspaceWindow` |
| `apply_markdown_separator` | method | 13152–13177 | 26 | — | `impl WorkspaceWindow` |
| `apply_markdown_wrap` | method | 13128–13150 | 23 | — | `impl WorkspaceWindow` |
| `apply_minimap_result` | method | 9435–9457 | 23 | — | `impl WorkspaceWindow` |
| `apply_pending_search_jump` | method | 8676–8725 | 50 | — | `impl WorkspaceWindow` |
| `apply_reconciled_vault` | method | 3996–4068 | 73 | — | `impl WorkspaceWindow` |
| `apply_save_result` | method | 10849–11127 | 279 | — | `impl WorkspaceWindow` |
| `apply_scrollbar_progress` | method | 12641–12731 | 91 | — | `impl WorkspaceWindow` |
| `apply_search_highlight_result` | method | 9045–9072 | 28 | — | `impl WorkspaceWindow` |
| `apply_search_input_history` | method | 7778–7788 | 11 | — | `impl WorkspaceWindow` |
| `apply_search_result` | method | 8858–8996 | 139 | — | `impl WorkspaceWindow` |
| `arm_pending_rename_preview` | method | 6666–6685 | 20 | — | `impl WorkspaceWindow` |
| `arm_scrollbar_drag` | method | 12609–12639 | 31 | — | `impl WorkspaceWindow` |
| `async_channel::{Receiver, Sender}` | use | 81–81 | 1 | — | `async_channel` |
| `begin_activity_rail_drag` | method | 16126–16132 | 7 | — | `impl WorkspaceWindow` |
| `begin_editor_click_selection` | method | 5233–5270 | 38 | — | `impl WorkspaceWindow` |
| `begin_editor_selection` | method | 5192–5231 | 40 | — | `impl WorkspaceWindow` |
| `begin_external_remove_export` | method | 14945–14955 | 11 | — | `impl WorkspaceWindow` |
| `begin_file_operation` | method | 6563–6636 | 74 | — | `impl WorkspaceWindow` |
| `begin_filter_pointer` | method | 7490–7531 | 42 | — | `impl WorkspaceWindow` |
| `begin_minimap_gesture` | method | 10602–10656 | 55 | — | `impl WorkspaceWindow` |
| `begin_move` | method | 6802–6815 | 14 | — | `impl WorkspaceWindow` |
| `begin_open_vault` | method | 11326–11339 | 14 | — | `impl WorkspaceWindow` |
| `begin_rename_on` | method | 6188–6227 | 40 | — | `impl WorkspaceWindow` |
| `begin_rename_selected` | method | 6170–6186 | 17 | — | `impl WorkspaceWindow` |
| `begin_right_pane_resize` | method | 12063–12071 | 9 | — | `impl WorkspaceWindow` |
| `begin_scrollbar_drag` | method | 12553–12575 | 23 | — | `impl WorkspaceWindow` |
| `begin_search_input_pointer` | method | 7244–7285 | 42 | — | `impl WorkspaceWindow` |
| `begin_sidebar_resize` | method | 11962–11965 | 4 | — | `impl WorkspaceWindow` |
| `begin_tab_drag_candidate` | method | 16208–16216 | 9 | — | `impl WorkspaceWindow` |
| `begin_trash` | method | 6857–6878 | 22 | — | `impl WorkspaceWindow` |
| `begin_tree_drag_candidate` | method | 11578–11590 | 13 | — | `impl WorkspaceWindow` |
| `block` | method | 1299–1301 | 3 | — | `impl EditorBlockLayout` |
| `bounds` | method | 1042–1049 | 8 | — | `impl EditorTextLayout` |
| `bounds_for_range` | method | 22610–22706 | 97 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `cancel_editor_scroll_tween` | method | 9915–9926 | 12 | — | `impl WorkspaceWindow` |
| `cancel_pending_caret_reveal` | method | 5874–5881 | 8 | — | `impl WorkspaceWindow` |
| `cancel_pending_file_operation_for` | method | 6654–6664 | 11 | — | `impl WorkspaceWindow` |
| `cancel_pending_vault_switch_for` | method | 11238–11248 | 11 | — | `impl WorkspaceWindow` |
| `caption` | mod | 319–319 | 1 | — | — |
| `caption::*` | use | 320–320 | 1 | — | `caption` |
| `capture_active_view_state` | method | 4957–4988 | 32 | — | `impl WorkspaceWindow` |
| `capture_edit_scroll_anchor` | method | 5814–5831 | 18 | — | `impl WorkspaceWindow` |
| `capture_live_view_state_if_changed` | method | 4990–5043 | 54 | — | `impl WorkspaceWindow` |
| `capture_sidebar_view_state_if_changed` | method | 14781–14793 | 13 | — | `impl WorkspaceWindow` |
| `capture_sidebar_view_state_model` | method | 14734–14779 | 46 | — | `impl WorkspaceWindow` |
| `caret_offset_after_edit` | method | 9085–9090 | 6 | — | `impl WorkspaceWindow` |
| `caret_position_for_index` | method | 1088–1103 | 16 | — | `impl EditorTextLayout` |
| `centre_editor_list_on_top` | method | 9799–9839 | 41 | — | `impl WorkspaceWindow` |
| `centre_outline_row` | method | 16880–16897 | 18 | — | `impl WorkspaceWindow` |
| `centred_scroll_row_offset` | method | 9772–9797 | 26 | — | `impl WorkspaceWindow` |
| `character_index_for_point` | method | 22708–22771 | 64 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `chrome_helpers` | mod | 380–380 | 1 | — | — |
| `chrome_helpers::*` | use | 381–381 | 1 | — | `chrome_helpers` |
| `clear_filter` | method | 7598–7608 | 11 | — | `impl WorkspaceWindow` |
| `clear_search_highlights` | method | 9074–9083 | 10 | — | `impl WorkspaceWindow` |
| `close_pending_tabs_for_document` | method | 13816–13837 | 22 | — | `impl WorkspaceWindow` |
| `close_settings` | method | 11954–11960 | 7 | — | `impl WorkspaceWindow` |
| `close_spotlight` | method | 8004–8023 | 20 | — | `impl WorkspaceWindow` |
| `close_tab` | method | 14076–14104 | 29 | — | `impl WorkspaceWindow` |
| `close_vault_switcher` | method | 11892–11901 | 10 | — | `impl WorkspaceWindow` |
| `collapse_tree_button` | method | 17255–17317 | 63 | — | `impl WorkspaceWindow` |
| `commit_read_aloud_proxy` | method | 7363–7374 | 12 | — | `impl WorkspaceWindow` |
| `commit_rename` | method | 6467–6561 | 95 | — | `impl WorkspaceWindow` |
| `compact_lru_if_needed` | method | 1569–1575 | 7 | — | `impl EditorPreparedBlockCache` |
| `compact_lru_if_needed` | method | 1638–1644 | 7 | — | `impl EditorShapedLineCache` |
| `compact_lru_if_needed` | method | 1707–1713 | 7 | — | `impl EditorNumberShapeCache` |
| `confirm_code_copy` | method | 3261–3294 | 34 | — | `impl WorkspaceWindow` |
| `confirm_external_close_save` | method | 14957–15051 | 95 | — | `impl WorkspaceWindow` |
| `context_create_parent` | method | 13886–13894 | 9 | — | `impl WorkspaceWindow` |
| `copy_editor_selection` | method | 13282–13299 | 18 | — | `impl WorkspaceWindow` |
| `copy_filter_selection` | method | 7666–7672 | 7 | — | `impl WorkspaceWindow` |
| `copy_rename_selection` | method | 6353–6362 | 10 | — | `impl WorkspaceWindow` |
| `copy_search_input_selection` | method | 13390–13396 | 7 | — | `impl WorkspaceWindow` |
| `copy_vault_switcher_selection` | method | 13342–13348 | 7 | — | `impl WorkspaceWindow` |
| `crate::platform::media_session::{MediaSession, MediaSession…` | use | 1–3 | 3 | — | `crate::platform::media_session` |
| `crate::{app_events::AppEvent, bootstrap::{self, WorkspaceIn…` | use | 4–80 | 77 | — | `crate::{app_events::AppEvent, bootstrap::{self, WorkspaceInit}, commands::*, find_in_file::{FindRequest, FindResult, FindWorker, replacement_edits}, font_catalog::{FontCatalogWorker, with_recommended_fonts}, git::{GitRepoState, GitRequest, GitResult, GitWorker}, inline_image::{InlineImageCache, InlineImageOwner, InlineImageRequest, InlineImageState, InlineImageWorker, supported_data_image_target}, minimap::{MinimapRequest, MinimapSnapshot, MinimapWorker}, models::{ActiveGitFileStatus, AppModel, EditScrollAnchor, EditorViewState, FindBarWidth, FindField, FindOptions, FindRevealAnchor, FindState, GitUiState, HistoricalPreview, PendingGitCommit, PendingSearchJump, SPOTLIGHT_FIELD_ANCHOR, SearchMode, SearchResultRow, SearchResultRowKind, SearchState, SpellingState, TabId, VaultModel, WorkspaceBlockTarget, spotlight_results_surface_height}, platform::paths::{move_prompt_options, plugin_prompt_options, theme_prompt_options, vault_prompt_options}, plugins::{PluginCatalog, PluginRunRequest, PluginRunResult, PluginStore, PluginWorker, TransformInvocation, TransformPlan, read_aloud::{BufferItemState, PlaybackStatus, READ_ALOUD_BASE_PREFETCH_AHEAD, READ_ALOUD_SLOW_PREFETCH_AHEAD, ReadAloudRecorder, ReadAloudState, ReadAloudWorker, RecordingRequest, RecordingState, RecordingStatus, SpeakEventKind, SpeakRequest, SpeechBackend}, tts_host::{self, PluginTtsBackend}}, render_telemetry::{self, Counter, Stage}, rich_clipboard, search_highlight::{SearchHighlightRequest, SearchHighlightResult, SearchHighlightWorker}, spellcheck::{SpellSuggestionRequest, SpellcheckRequest, SpellcheckResult, SpellcheckWorker}, spelling::SpellingWorker, spotlight::{commands::{SpotlightCommandAction, SpotlightCommandMatch}, frecency, model::{SpotlightItem, SpotlightScope, SpotlightScopeKind}}, theme, ui::{conflict_banner::CONFLICT_COPY, editor::{EDITOR_BLANK_LINE_HEIGHT, EDITOR_BOTTOM_PADDING, EDITOR_FALLBACK_CH_EM, EDITOR_HIDDEN_LINE_HEIGHT, EDITOR_HORIZONTAL_PADDING, EDITOR_READABLE_COLUMNS, EDITOR_TOP_PADDING, readable_content_width}, editor_block, file_tree::{VisibleTreeRow, flat_files_with_manual_order, matching_rows_with_manual_order, move_manual_path_before, ordered_flat_file_paths, ordered_paths, visible_rows_with_manual_order}, filter_field::{FilterField, FilterTarget}, icons, quick_open::{MAX_VISIBLE_RESULTS, MODAL_WIDTH}, right_pane::{self, RightPaneContent}, search_panel::{SEARCH_INPUT_HEIGHT, SEARCH_RESULT_HEIGHT, result_file_name, search_preview_excerpt, single_line_snippet, snippet_highlights}, shell::{ACCENT, ACTIVE_SEARCH_MATCH_BG, BG_CODE, BG_EDITOR, BG_HOVER, BG_ROOT, BG_SELECTED, BG_SIDEBAR, BG_TAB, BG_TAB_ACTIVE, BG_TAB_BAR, BG_TAB_INACTIVE, BORDER, CODE, EDITOR_SELECTION_BG, ERROR, ICON, ICON_MUTED, LINK, READ_ALOUD_LINE_BG, SCROLLBAR_THUMB, SEARCH_MATCH_BG, SEARCH_MATCH_OUTLINE, SUCCESS, TEXT, TEXT_CHROME, TEXT_MUTED, UI_FONT_FAMILY, WARNING}, sidebar::{FLAT_TWO_LINE_ROW_HEIGHT, SIDEBAR_TOOLBAR_HEIGHT, TREE_ROW_HEIGHT}, status_bar::save_label, tab_bar` |
| `current_editor_top_source_line` | method | 10760–10773 | 14 | — | `impl WorkspaceWindow` |
| `current_search_len` | method | 7975–7981 | 7 | — | `impl WorkspaceWindow` |
| `cut_editor_selection` | method | 13301–13329 | 29 | — | `impl WorkspaceWindow` |
| `cut_filter_selection` | method | 7674–7681 | 8 | — | `impl WorkspaceWindow` |
| `cut_rename_selection` | method | 6364–6374 | 11 | — | `impl WorkspaceWindow` |
| `cut_search_input_selection` | method | 13398–13404 | 7 | — | `impl WorkspaceWindow` |
| `cut_vault_switcher_selection` | method | 13350–13360 | 11 | — | `impl WorkspaceWindow` |
| `cycle_tab` | method | 13854–13868 | 15 | — | `impl WorkspaceWindow` |
| `default_rename_stem` | method | 6397–6433 | 37 | — | `impl WorkspaceWindow` |
| `delete_filter_text` | method | 7587–7596 | 10 | — | `impl WorkspaceWindow` |
| `delete_search_input_text` | method | 7843–7861 | 19 | — | `impl WorkspaceWindow` |
| `detach_removed_external_document` | method | 14820–14856 | 37 | — | `impl WorkspaceWindow` |
| `disable_sidebar_follow_for_manual_scroll` | method | 14431–14462 | 32 | — | `impl WorkspaceWindow` |
| `display_name_for_path` | method | 8200–8204 | 5 | — | `impl WorkspaceWindow` |
| `display_name_for_search_path` | method | 8219–8224 | 6 | — | `impl WorkspaceWindow` |
| `display_path_item_detail` | method | 8226–8236 | 11 | — | `impl WorkspaceWindow` |
| `document_id_for_relative_path` | method | 14795–14802 | 8 | — | `impl WorkspaceWindow` |
| `document_language_for_path` | method | 8206–8217 | 12 | — | `impl WorkspaceWindow` |
| `drain_media_session_events` | method | 3427–3465 | 39 | — | `impl WorkspaceWindow` |
| `drain_open_requests` | method | 3296–3323 | 28 | — | `impl WorkspaceWindow` |
| `drop` | method | 22227–22254 | 28 | — | `impl Drop for WorkspaceWindow` |
| `edit_history` | method | 13587–13650 | 64 | — | `impl WorkspaceWindow` |
| `editor_accepts_platform_input` | method | 5754–5773 | 20 | — | `impl WorkspaceWindow` |
| `editor_auto_minimap_line_count` | method | 9567–9590 | 24 | — | `impl WorkspaceWindow` |
| `editor_block_for_offset` | method | 9885–9906 | 22 | — | `impl WorkspaceWindow` |
| `editor_block_line_height` | method | 12117–12129 | 13 | — | `impl WorkspaceWindow` |
| `editor_block_line_metric` | method | 12131–12142 | 12 | — | `impl WorkspaceWindow` |
| `editor_drag_autoscroll_velocity` | method | 5301–5310 | 10 | — | `impl WorkspaceWindow` |
| `editor_focus_mode_active` | method | 19030–19034 | 5 | — | `impl WorkspaceWindow` |
| `editor_is_historical_preview` | method | 10720–10729 | 10 | — | `impl WorkspaceWindow` |
| `editor_is_read_only` | method | 9380–9391 | 12 | — | `impl WorkspaceWindow` |
| `editor_measured_row_height` | method | 10212–10233 | 22 | — | `impl WorkspaceWindow` |
| `editor_page_anchor_is_current` | method | 10418–10427 | 10 | — | `impl WorkspaceWindow` |
| `editor_page_base_line` | method | 10400–10416 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_controls_enabled` | method | 10525–10547 | 23 | — | `impl WorkspaceWindow` |
| `editor_page_down_target` | method | 10333–10359 | 27 | — | `impl WorkspaceWindow` |
| `editor_page_history_is_stale` | method | 10494–10504 | 11 | — | `impl WorkspaceWindow` |
| `editor_page_math` | mod | 633–633 | 1 | — | — |
| `editor_page_math::*` | use | 634–634 | 1 | — | `editor_page_math` |
| `editor_page_metric_row_height` | method | 10193–10210 | 18 | — | `impl WorkspaceWindow` |
| `editor_page_metric_target` | method | 10361–10398 | 38 | — | `impl WorkspaceWindow` |
| `editor_page_overlap_px` | method | 10235–10238 | 4 | — | `impl WorkspaceWindow` |
| `editor_page_path` | method | 10250–10280 | 31 | — | `impl WorkspaceWindow` |
| `editor_page_remembered_target` | method | 10429–10445 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_row_height` | method | 10175–10191 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_step_px` | method | 10240–10248 | 9 | — | `impl WorkspaceWindow` |
| `editor_page_target` | method | 10295–10331 | 37 | — | `impl WorkspaceWindow` |
| `editor_pointer` | mod | 23823–23823 | 1 | — | — |
| `editor_pointer::*` | use | 23824–23824 | 1 | — | `editor_pointer` |
| `editor_pointer_rows_are_current` | method | 10282–10293 | 12 | — | `impl WorkspaceWindow` |
| `editor_position_authority` | method | 12155–12162 | 8 | — | `impl WorkspaceWindow` |
| `editor_render` | mod | 22783–22783 | 1 | — | — |
| `editor_render::*` | use | 22784–22784 | 1 | — | `editor_render` |
| `editor_row_offset_in_block` | method | 9841–9883 | 43 | — | `impl WorkspaceWindow` |
| `editor_scroll` | mod | 23839–23839 | 1 | — | — |
| `editor_scroll::*` | use | 23840–23840 | 1 | — | `editor_scroll` |
| `editor_scroll_owned_by_hand` | method | 12144–12153 | 10 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_observed_units` | method | 12228–12307 | 80 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_row_height` | method | 12105–12115 | 11 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_target_offset` | method | 12309–12378 | 70 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_units` | method | 12164–12226 | 63 | — | `impl WorkspaceWindow` |
| `editor_shaping` | mod | 1304–1304 | 1 | — | — |
| `editor_shaping::*` | use | 1305–1305 | 1 | — | `editor_shaping` |
| `editor_source_line_is_on_screen` | method | 9119–9140 | 22 | — | `impl WorkspaceWindow` |
| `editor_text_metrics` | method | 1810–1847 | 38 | — | `impl EditorSurface` |
| `end_editor_selection` | method | 5296–5299 | 4 | — | `impl WorkspaceWindow` |
| `end_filter_drag` | method | 7557–7559 | 3 | — | `impl WorkspaceWindow` |
| `end_right_pane_resize` | method | 12095–12103 | 9 | — | `impl WorkspaceWindow` |
| `end_scrollbar_drag` | method | 12823–12835 | 13 | — | `impl WorkspaceWindow` |
| `end_search_input_drag` | method | 7318–7320 | 3 | — | `impl WorkspaceWindow` |
| `end_sidebar_resize` | method | 11993–12000 | 8 | — | `impl WorkspaceWindow` |
| `ensure_active_caret_visible` | method | 5970–5980 | 11 | — | `impl WorkspaceWindow` |
| `ensure_active_caret_visible_after_edit` | method | 5982–5990 | 9 | — | `impl WorkspaceWindow` |
| `ensure_manual_flat_file_order_seeded` | method | 11367–11387 | 21 | — | `impl WorkspaceWindow` |
| `ensure_manual_tree_order_seeded` | method | 11345–11365 | 21 | — | `impl WorkspaceWindow` |
| `ensure_note_loaded` | method | 4776–4811 | 36 | — | `impl WorkspaceWindow` |
| `enter_current_file_spotlight_scope` | method | 8481–8509 | 29 | — | `impl WorkspaceWindow` |
| `enter_sidebar_file_view` | method | 11797–11821 | 25 | — | `impl WorkspaceWindow` |
| `enter_spotlight_scope` | method | 8471–8479 | 9 | — | `impl WorkspaceWindow` |
| `execute_spotlight_command` | method | 8522–8560 | 39 | — | `impl WorkspaceWindow` |
| `expand_tree_ancestors_for_file` | method | 14378–14403 | 26 | — | `impl WorkspaceWindow` |
| `expected_search_index_files` | method | 4507–4544 | 38 | — | `impl WorkspaceWindow` |
| `extend_editor_selection` | method | 5272–5294 | 23 | — | `impl WorkspaceWindow` |
| `extend_editor_selection_to_pointer` | method | 5393–5412 | 20 | — | `impl WorkspaceWindow` |
| `external_display_name_for_path` | method | 8192–8198 | 7 | — | `impl WorkspaceWindow` |
| `external_entry_statuses` | method | 8119–8155 | 37 | — | `impl WorkspaceWindow` |
| `external_flat` | mod | 672–672 | 1 | — | — |
| `external_flat::*` | use | 673–673 | 1 | — | `external_flat` |
| `file_id_for_document` | method | 3375–3381 | 7 | — | `impl WorkspaceWindow` |
| `filter_accepts_platform_input` | method | 7400–7402 | 3 | — | `impl WorkspaceWindow` |
| `filter_bounds_for` | method | 7416–7419 | 4 | — | `impl WorkspaceWindow` |
| `filter_field` | method | 7334–7342 | 9 | — | `impl WorkspaceWindow` |
| `filter_field_mut` | method | 7344–7351 | 8 | — | `impl WorkspaceWindow` |
| `filter_utf16_for_point` | method | 7421–7455 | 35 | — | `impl WorkspaceWindow` |
| `find` | mod | 2472–2472 | 1 | — | — |
| `find_helpers` | mod | 23820–23820 | 1 | — | — |
| `find_helpers::*` | use | 23821–23821 | 1 | — | `find_helpers` |
| `finish_activity_rail_gesture` | method | 16152–16178 | 27 | — | `impl WorkspaceWindow` |
| `finish_ime_composition` | method | 5775–5782 | 8 | — | `impl WorkspaceWindow` |
| `finish_minimap_gesture` | method | 10704–10718 | 15 | — | `impl WorkspaceWindow` |
| `finish_move_destination` | method | 6817–6855 | 39 | — | `impl WorkspaceWindow` |
| `finish_scroll_editor_to_top` | method | 19417–19437 | 21 | — | `impl WorkspaceWindow` |
| `finish_tab_drag` | method | 16276–16301 | 26 | — | `impl WorkspaceWindow` |
| `finish_tree_drag` | method | 11610–11710 | 101 | — | `impl WorkspaceWindow` |
| `flat_row_height` | method | 14598–14611 | 14 | — | `impl WorkspaceWindow` |
| `fmt` | mod | 669–669 | 1 | — | — |
| `fmt::*` | use | 670–670 | 1 | — | `fmt` |
| `focus_editor_body_start` | method | 6435–6465 | 31 | — | `impl WorkspaceWindow` |
| `focus_filter` | method | 7457–7477 | 21 | — | `impl WorkspaceWindow` |
| `focus_handle` | method | 22775–22777 | 3 | — | `impl Focusable for WorkspaceWindow` |
| `font_family_for_target` | method | 20982–20989 | 8 | — | `impl WorkspaceWindow` |
| `formatting_targets_editor` | method | 13092–13101 | 10 | — | `impl WorkspaceWindow` |
| `from_preference` | method | 815–827 | 13 | — | `impl SettingsSection` |
| `get` | method | 1490–1502 | 13 | — | `impl EditorTableMetricsCache` |
| `get_or_insert_with` | method | 1529–1567 | 39 | — | `impl EditorPreparedBlockCache` |
| `get_or_insert_with` | method | 1601–1636 | 36 | — | `impl EditorShapedLineCache` |
| `get_or_insert_with` | method | 1670–1705 | 36 | — | `impl EditorNumberShapeCache` |
| `git` | mod | 2462–2462 | 1 | — | — |
| `gpui::{AnyElement, AnyWindowHandle, App, AppContext, Border…` | use | 82–91 | 10 | — | `gpui::{AnyElement, AnyWindowHandle, App, AppContext, BorderStyle, Bounds, ClipboardItem, Context, Corners, CursorStyle, DefiniteLength, Edges, ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable, FontWeight, HighlightStyle, Hsla, KeyDownEvent, ListAlignment, ListOffset, ListScrollEvent, ListState, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, Rgba, ScrollWheelEvent, ShapedLine, SharedString, StatefulInteractiveElement, StyledText, TextAlign, TextLayout, TextRun, Timer, UTF16Selection, WeakEntity, Window, WindowControlArea, canvas, div, fill, font, img, list, outline, prelude` |
| `handle_external_deltas` | method | 4199–4292 | 94 | — | `impl WorkspaceWindow` |
| `handle_filter_key` | method | 7610–7664 | 55 | — | `impl WorkspaceWindow` |
| `handle_global_search_key` | method | 6921–6991 | 71 | — | `impl WorkspaceWindow` |
| `handle_rename_key` | method | 6229–6351 | 123 | — | `impl WorkspaceWindow` |
| `handle_search_key` | method | 6908–6919 | 12 | — | `impl WorkspaceWindow` |
| `handle_spotlight_key` | method | 7863–7973 | 111 | — | `impl WorkspaceWindow` |
| `handle_vault_switcher_key` | method | 7077–7171 | 95 | — | `impl WorkspaceWindow` |
| `history_button` | method | 19199–19227 | 29 | — | `impl WorkspaceWindow` |
| `impl Drop for WorkspaceWindow` | trait impl | 22226–22255 | 30 | — | — |
| `impl EditorBlockLayout` | impl | 1298–1302 | 5 | — | — |
| `impl EditorNumberShapeCache` | impl | 1664–1731 | 68 | — | — |
| `impl EditorPreparedBlockCache` | impl | 1523–1593 | 71 | — | — |
| `impl EditorShapedLineCache` | impl | 1595–1662 | 68 | — | — |
| `impl EditorSurface` | impl | 1756–1848 | 93 | — | — |
| `impl EditorTableMetricsCache` | impl | 1489–1521 | 33 | — | — |
| `impl EditorTextLayout` | impl | 1027–1283 | 257 | — | — |
| `impl EntityInputHandler for WorkspaceWindow` | trait impl | 22257–22772 | 516 | — | — |
| `impl FileOperationKind` | impl | 982–1000 | 19 | — | — |
| `impl Focusable for WorkspaceWindow` | trait impl | 22774–22778 | 5 | — | — |
| `impl FontSettingTarget` | impl | 838–847 | 10 | — | — |
| `impl PendingEditorBlockLayout` | impl | 1360–1370 | 11 | — | — |
| `impl Render for EditorSurface` | trait impl | 22786–23559 | 774 | — | — |
| `impl Render for WorkspaceWindow` | trait impl | 23561–23818 | 258 | — | — |
| `impl SettingsSection` | impl | 786–828 | 43 | — | — |
| `impl WorkspaceWindow` | impl | 2479–22224 | 19746 | — | — |
| `index_for_position` | method | 1262–1282 | 21 | — | `impl EditorTextLayout` |
| `inkvault_core::{DocumentId, FileId, Revision, SourceOffset,…` | use | 92–138 | 47 | — | `inkvault_core::{DocumentId, FileId, Revision, SourceOffset, Utf16Offset, VaultRelativePath, display_map::{CodeBlockPart, DisplayMap, MarkdownTableAlignment, MarkdownTableColumns, MarkdownTableRowKind, VisualBlock, distribute_table_column_widths, inline_reveal_spans_at, visible_byte_to_source}, document::{CoordinateMapper, Document, EditOutcome, EditorAdapter, SourceTextEdit, encode_utf8, load_note_file}, external_workspace::{DocumentLanguage, ExternalEntry, ExternalFileStatus, ExternalWorkspaceSession, create_unsourced_mirror_entry, discard_external_entry, display_name_from_source, export_external_entry, export_external_entry_to, external_workspace_root, prepare_external_workspace, remove_external_entry_if_safe, reobserve_external_existence, save_external_session}, links::{LinkResolution, external_link_at, internal_link_at, resolve_wikilink}, markdown::{OutlineHeading, active_outline_index, source_line_index_at}, quick_open::{PathItem, PathItemKind}, save::{ConflictObservation, ConflictToken, ContentFingerprint, SaveBase, SaveFailure, SaveIntent, SaveRequest, SaveResult, SaveState, SaveWorker, worker::write_copy_atomic}, session::{AppSettings, DEFAULT_CODE_FONT_FAMILY, DEFAULT_EDITOR_FONT_FAMILY, DEFAULT_EDITOR_FONT_SIZE, DEFAULT_TREE_FONT_FAMILY, DEFAULT_TREE_FONT_SIZE, DEFAULT_UI_FONT_FAMILY, DEFAULT_UI_FONT_SIZE, MINIMAP_WIDTH_MAX, MINIMAP_WIDTH_MIN, MINIMAP_WIDTH_STEP, MinimapMode, RightPaneMode, SIDEBAR_DEFAULT_WIDTH, SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH, SettingsSectionPreference, ThemeModePreference, ThemeSelection, TreeSortMode, UI_ZOOM_MAX, UI_ZOOM_MIN, VaultSession, next_read_aloud_style, read_aloud_style_label, save_settings, save_vault_session}, shell::{EffectiveShell, PersistedShellProfile, PrefValue, ShellInput, ShellKey, ShellProfile, ShellSoftOverrides, SidebarSurface, resolve}, speech::{SpeechChunkPolicy, build_speech_plan_with_policy}, vault` |
| `inkvault_search_index::{IndexCommand, IndexDocument, IndexE…` | use | 139–143 | 5 | — | `inkvault_search_index::{IndexCommand, IndexDocument, IndexExpectedDocument, IndexWriter, QueryInterpretationKind, SearchRequest, SearchScope, SearchWorker, SearchWorkerResult, keyboard_layout_alternative, query` |
| `insert` | method | 1504–1520 | 17 | — | `impl EditorTableMetricsCache` |
| `install_sidebar_scroll_handlers` | method | 14481–14529 | 49 | — | `impl WorkspaceWindow` |
| `invalidate_search_dispatch` | method | 8025–8035 | 11 | — | `impl WorkspaceWindow` |
| `is_temporary_workspace` | method | 8108–8117 | 10 | — | `impl WorkspaceWindow` |
| `iteration27_rename_tests` | mod | 23898–23899 | 2 | — | — |
| `iteration33_table_layout_tests` | mod | 23895–23896 | 2 | — | — |
| `jump_scrollbar_from_pointer` | method | 12577–12607 | 31 | — | `impl WorkspaceWindow` |
| `keep_mine` | method | 13975–14003 | 29 | — | `impl WorkspaceWindow` |
| `keystroke_attempts_edit` | method | 9393–9405 | 13 | — | `impl WorkspaceWindow` |
| `landing` | mod | 692–692 | 1 | — | — |
| `landing::LandingWindow` | use | 693–693 | 1 | pub | `landing` |
| `leave_spotlight_scope` | method | 8511–8520 | 10 | — | `impl WorkspaceWindow` |
| `len` | method | 1028–1033 | 6 | — | `impl EditorTextLayout` |
| `lifecycle_helpers` | mod | 23886–23886 | 1 | — | — |
| `lifecycle_helpers::*` | use | 23887–23887 | 1 | — | `lifecycle_helpers` |
| `line_height` | method | 1035–1040 | 6 | — | `impl EditorTextLayout` |
| `live_position_for_historical_offset` | method | 10731–10758 | 28 | — | `impl WorkspaceWindow` |
| `managed_mirror_forced_base` | method | 14922–14938 | 17 | — | `impl WorkspaceWindow` |
| `mark_decorations_dirty` | method | 14230–14232 | 3 | — | `impl WorkspaceWindow` |
| `mark_session_dirty` | method | 14148–14156 | 9 | — | `impl WorkspaceWindow` |
| `markdown_formatting_document` | method | 13103–13126 | 24 | — | `impl WorkspaceWindow` |
| `marked_text_range` | method | 22377–22414 | 38 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `maybe_autosave` | method | 10775–10796 | 22 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_minimap` | method | 9459–9538 | 80 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_search` | method | 8727–8856 | 130 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_search_highlights` | method | 8998–9043 | 46 | — | `impl WorkspaceWindow` |
| `maybe_persist_decorations` | method | 14234–14292 | 59 | — | `impl WorkspaceWindow` |
| `maybe_persist_session` | method | 14158–14217 | 60 | — | `impl WorkspaceWindow` |
| `maybe_reconcile_index_health` | method | 4546–4774 | 229 | — | `impl WorkspaceWindow` |
| `minimap_band_geometry` | method | 10574–10588 | 15 | — | `impl WorkspaceWindow` |
| `minimap_band_scale` | method | 10549–10557 | 9 | — | `impl WorkspaceWindow` |
| `minimap_bottom_padding_units` | method | 9686–9697 | 12 | — | `impl WorkspaceWindow` |
| `minimap_effective_max_columns` | method | 9540–9546 | 7 | — | `impl WorkspaceWindow` |
| `minimap_pointer_ratio` | method | 10596–10600 | 5 | — | `impl WorkspaceWindow` |
| `minimap_scroll_progress` | method | 9672–9684 | 13 | — | `impl WorkspaceWindow` |
| `minimap_should_reserve` | method | 9548–9565 | 18 | — | `impl WorkspaceWindow` |
| `minimap_total_rows` | method | 10590–10594 | 5 | — | `impl WorkspaceWindow` |
| `minimap_viewport_rows` | method | 9592–9670 | 79 | — | `impl WorkspaceWindow` |
| `move_filter_caret` | method | 7561–7563 | 3 | — | `impl WorkspaceWindow` |
| `move_filter_caret_to_edge` | method | 7565–7568 | 4 | — | `impl WorkspaceWindow` |
| `move_global_search_selection` | method | 7983–8002 | 20 | — | `impl WorkspaceWindow` |
| `move_search_input_caret` | method | 7717–7741 | 25 | — | `impl WorkspaceWindow` |
| `move_search_input_caret_to_edge` | method | 7743–7758 | 16 | — | `impl WorkspaceWindow` |
| `move_vertical_caret_visual` | method | 6095–6168 | 74 | — | `impl WorkspaceWindow` |
| `navigate_history` | method | 4917–4955 | 39 | — | `impl WorkspaceWindow` |
| `navigate_to_file` | method | 4813–4863 | 51 | — | `impl WorkspaceWindow` |
| `new` | method | 1757–1774 | 18 | — | `impl EditorSurface` |
| `new` | method | 2480–2927 | 448 | pub | `impl WorkspaceWindow` |
| `new_folder_button` | method | 17609–17637 | 29 | — | `impl WorkspaceWindow` |
| `new_note_button` | method | 17579–17607 | 29 | — | `impl WorkspaceWindow` |
| `next_stamp` | method | 1524–1527 | 4 | — | `impl EditorPreparedBlockCache` |
| `next_stamp` | method | 1596–1599 | 4 | — | `impl EditorShapedLineCache` |
| `next_stamp` | method | 1665–1668 | 4 | — | `impl EditorNumberShapeCache` |
| `normalized_search_input_utf16_range` | method | 7188–7194 | 7 | — | `impl WorkspaceWindow` |
| `normalized_vault_switcher_utf16_range` | method | 6997–7003 | 7 | — | `impl WorkspaceWindow` |
| `on_close_tab` | method | 13839–13844 | 6 | — | `impl WorkspaceWindow` |
| `on_copy` | method | 13492–13509 | 18 | — | `impl WorkspaceWindow` |
| `on_cut` | method | 13510–13527 | 18 | — | `impl WorkspaceWindow` |
| `on_insert_separator` | method | 13279–13281 | 3 | — | `impl WorkspaceWindow` |
| `on_keep_mine` | method | 14005–14007 | 3 | — | `impl WorkspaceWindow` |
| `on_key_down` | method | 5414–5752 | 339 | — | `impl WorkspaceWindow` |
| `on_new_folder` | method | 13875–13879 | 5 | — | `impl WorkspaceWindow` |
| `on_new_note` | method | 13870–13874 | 5 | — | `impl WorkspaceWindow` |
| `on_next_tab` | method | 13846–13848 | 3 | — | `impl WorkspaceWindow` |
| `on_open_link` | method | 9198–9211 | 14 | — | `impl WorkspaceWindow` |
| `on_open_settings` | method | 9213–9215 | 3 | — | `impl WorkspaceWindow` |
| `on_open_vault` | method | 11341–11343 | 3 | — | `impl WorkspaceWindow` |
| `on_open_vault_manager` | method | 9217–9224 | 8 | — | `impl WorkspaceWindow` |
| `on_paste` | method | 13528–13545 | 18 | — | `impl WorkspaceWindow` |
| `on_paste_plain_text` | method | 13546–13566 | 21 | — | `impl WorkspaceWindow` |
| `on_previous_tab` | method | 13850–13852 | 3 | — | `impl WorkspaceWindow` |
| `on_quick_open` | method | 12918–12945 | 28 | — | `impl WorkspaceWindow` |
| `on_redo` | method | 13083–13090 | 8 | — | `impl WorkspaceWindow` |
| `on_reload_disk` | method | 14034–14036 | 3 | — | `impl WorkspaceWindow` |
| `on_rename_selected` | method | 6897–6906 | 10 | — | `impl WorkspaceWindow` |
| `on_save_copy` | method | 14072–14074 | 3 | — | `impl WorkspaceWindow` |
| `on_save_note` | method | 13021–13073 | 53 | — | `impl WorkspaceWindow` |
| `on_search_all` | method | 12971–12973 | 3 | — | `impl WorkspaceWindow` |
| `on_select_all` | method | 13567–13586 | 20 | — | `impl WorkspaceWindow` |
| `on_toggle_bold` | method | 13232–13234 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_code_block` | method | 13258–13265 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_editor_focus` | method | 11861–11868 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_1` | method | 13267–13269 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_2` | method | 13271–13273 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_3` | method | 13275–13277 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_inline_code` | method | 13249–13256 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_italic` | method | 13236–13238 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_sidebar` | method | 11870–11872 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_strikethrough` | method | 13240–13247 | 8 | — | `impl WorkspaceWindow` |
| `on_tree_click` | method | 5095–5125 | 31 | — | `impl WorkspaceWindow` |
| `on_tree_double_click` | method | 5142–5157 | 16 | — | `impl WorkspaceWindow` |
| `on_undo` | method | 13075–13082 | 8 | — | `impl WorkspaceWindow` |
| `on_zoom_in` | method | 9226–9230 | 5 | — | `impl WorkspaceWindow` |
| `on_zoom_out` | method | 9232–9236 | 5 | — | `impl WorkspaceWindow` |
| `on_zoom_reset` | method | 9238–9242 | 5 | — | `impl WorkspaceWindow` |
| `open_empty_tab` | method | 4870–4882 | 13 | — | `impl WorkspaceWindow` |
| `open_known_vault` | method | 11903–11910 | 8 | — | `impl WorkspaceWindow` |
| `open_link_at` | method | 9142–9196 | 55 | — | `impl WorkspaceWindow` |
| `open_settings` | method | 11927–11952 | 26 | — | `impl WorkspaceWindow` |
| `open_vault_manager` | method | 11912–11925 | 14 | — | `impl WorkspaceWindow` |
| `ordered_activity_rail_plugin_commands` | method | 16092–16118 | 27 | — | `impl WorkspaceWindow` |
| `ordered_activity_rail_system_keys` | method | 16081–16090 | 10 | — | `impl WorkspaceWindow` |
| `overlays` | mod | 764–764 | 1 | — | — |
| `overlays::*` | use | 765–765 | 1 | — | `overlays` |
| `page_control` | method | 19124–19172 | 49 | — | `impl WorkspaceWindow` |
| `page_editor_viewport` | method | 10107–10173 | 67 | — | `impl WorkspaceWindow` |
| `paste_editor_clipboard` | method | 13422–13432 | 11 | — | `impl WorkspaceWindow` |
| `paste_editor_clipboard_inner` | method | 13439–13473 | 35 | — | `impl WorkspaceWindow` |
| `paste_editor_clipboard_literal` | method | 13434–13437 | 4 | — | `impl WorkspaceWindow` |
| `paste_filter_clipboard` | method | 7683–7691 | 9 | — | `impl WorkspaceWindow` |
| `paste_rename_clipboard` | method | 6376–6386 | 11 | — | `impl WorkspaceWindow` |
| `paste_search_input_clipboard` | method | 13406–13412 | 7 | — | `impl WorkspaceWindow` |
| `paste_vault_switcher_clipboard` | method | 13362–13370 | 9 | — | `impl WorkspaceWindow` |
| `persist_app_settings` | method | 11750–11760 | 11 | — | `impl WorkspaceWindow` |
| `persist_vault_metadata` | method | 11712–11720 | 9 | — | `impl WorkspaceWindow` |
| `persist_vault_presentation` | method | 11722–11748 | 27 | — | `impl WorkspaceWindow` |
| `place_manual_flat_file_path_after` | method | 11514–11548 | 35 | — | `impl WorkspaceWindow` |
| `place_manual_tree_path_after` | method | 11460–11512 | 53 | — | `impl WorkspaceWindow` |
| `platform_edit_applied` | method | 5784–5812 | 29 | — | `impl WorkspaceWindow` |
| `plugin_manifest_color` | fn | 852–866 | 15 | — | — |
| `plugins` | mod | 2460–2460 | 1 | — | — |
| `position_for_index` | method | 1051–1063 | 13 | — | `impl EditorTextLayout` |
| `preference` | method | 801–813 | 13 | — | `impl SettingsSection` |
| `prepare_editor_surface` | method | 19470–19639 | 170 | — | `impl WorkspaceWindow` |
| `prepare_search_result_rows` | method | 17863–17913 | 51 | — | `impl WorkspaceWindow` |
| `progress_message` | method | 992–999 | 8 | — | `impl FileOperationKind` |
| `projection_generation` | method | 1776–1786 | 11 | — | `impl EditorSurface` |
| `prune` | method | 1577–1592 | 16 | — | `impl EditorPreparedBlockCache` |
| `prune` | method | 1646–1661 | 16 | — | `impl EditorShapedLineCache` |
| `prune` | method | 1715–1730 | 16 | — | `impl EditorNumberShapeCache` |
| `prune_unreferenced_clean_documents` | method | 14106–14114 | 9 | — | `impl WorkspaceWindow` |
| `queue_active_caret_reveal_after_layout` | method | 5852–5872 | 21 | — | `impl WorkspaceWindow` |
| `queue_managed_mirror_flush` | method | 14940–14943 | 4 | — | `impl WorkspaceWindow` |
| `queue_save` | method | 10798–10847 | 50 | — | `impl WorkspaceWindow` |
| `rail_button` | method | 19989–20042 | 54 | — | `impl WorkspaceWindow` |
| `rail_flat_files_button` | method | 17387–17402 | 16 | — | `impl WorkspaceWindow` |
| `rail_open_vault_button` | method | 17364–17385 | 22 | — | `impl WorkspaceWindow` |
| `rail_plugin_button` | method | 17404–17455 | 52 | — | `impl WorkspaceWindow` |
| `rail_plugin_overflow_button` | method | 17457–17503 | 47 | — | `impl WorkspaceWindow` |
| `rail_search_button` | method | 17343–17362 | 20 | — | `impl WorkspaceWindow` |
| `range_row_rects` | method | 1159–1260 | 102 | — | `impl EditorTextLayout` |
| `read_aloud` | mod | 2464–2464 | 1 | — | — |
| `read_aloud_helpers` | mod | 23845–23845 | 1 | — | — |
| `read_aloud_helpers::*` | use | 23846–23846 | 1 | — | `read_aloud_helpers` |
| `reconcile_manual_created_paths` | method | 11550–11576 | 27 | — | `impl WorkspaceWindow` |
| `record_editor_page_target` | method | 10447–10492 | 46 | — | `impl WorkspaceWindow` |
| `refresh_external_quick_open_items` | method | 8238–8273 | 36 | — | `impl WorkspaceWindow` |
| `refresh_global_search_fast` | method | 8427–8469 | 43 | — | `impl WorkspaceWindow` |
| `refresh_spotlight_fast` | method | 8275–8425 | 151 | — | `impl WorkspaceWindow` |
| `reindex_vault_deltas` | method | 4294–4505 | 212 | — | `impl WorkspaceWindow` |
| `release_filter_fields` | method | 7479–7488 | 10 | — | `impl WorkspaceWindow` |
| `release_read_aloud_proxy_field` | method | 7376–7387 | 12 | — | `impl WorkspaceWindow` |
| `reload_disk` | method | 14009–14032 | 24 | — | `impl WorkspaceWindow` |
| `reload_document_preserving_view` | method | 4113–4161 | 49 | — | `impl WorkspaceWindow` |
| `remove_external_entry_now` | method | 14858–14897 | 40 | — | `impl WorkspaceWindow` |
| `remove_vault_metadata_path_prefix` | method | 11429–11458 | 30 | — | `impl WorkspaceWindow` |
| `rename_helpers` | mod | 23829–23829 | 1 | — | — |
| `rename_helpers::*` | use | 23830–23830 | 1 | — | `rename_helpers` |
| `render` | method | 22787–23558 | 772 | — | `impl Render for EditorSurface` |
| `render` | method | 23562–23817 | 256 | — | `impl Render for WorkspaceWindow` |
| `render_activity_rail` | method | 19943–19987 | 45 | — | `impl WorkspaceWindow` |
| `render_activity_rail_plugin_overflow` | method | 17505–17577 | 73 | — | `impl WorkspaceWindow` |
| `render_conflict_banner` | method | 19734–19791 | 58 | — | `impl WorkspaceWindow` |
| `render_document_breadcrumbs` | method | 18439–18597 | 159 | — | `impl WorkspaceWindow` |
| `render_document_more_control` | method | 18996–19028 | 33 | — | `impl WorkspaceWindow` |
| `render_editor` | method | 19641–19732 | 92 | — | `impl WorkspaceWindow` |
| `render_editor_focus_control` | method | 19174–19197 | 24 | — | `impl WorkspaceWindow` |
| `render_editor_page_controls` | method | 19103–19122 | 20 | — | `impl WorkspaceWindow` |
| `render_filter_field` | method | 16319–16506 | 188 | — | `impl WorkspaceWindow` |
| `render_flat_files` | method | 15577–16079 | 503 | — | `impl WorkspaceWindow` |
| `render_font_picker` | method | 21082–21222 | 141 | — | `impl WorkspaceWindow` |
| `render_global_search` | method | 18001–18437 | 437 | — | `impl WorkspaceWindow` |
| `render_outline_pane` | method | 16899–17015 | 117 | — | `impl WorkspaceWindow` |
| `render_right_pane` | method | 16693–16785 | 93 | — | `impl WorkspaceWindow` |
| `render_right_pane_body` | method | 16810–16824 | 15 | — | `impl WorkspaceWindow` |
| `render_right_pane_header` | method | 16787–16808 | 22 | — | `impl WorkspaceWindow` |
| `render_right_pane_switcher` | method | 17101–17121 | 21 | — | `impl WorkspaceWindow` |
| `render_scrollbar` | method | 12837–12917 | 81 | — | `impl WorkspaceWindow` |
| `render_search_correction_strip` | method | 17738–17823 | 86 | — | `impl WorkspaceWindow` |
| `render_search_stats_strip` | method | 17825–17861 | 37 | — | `impl WorkspaceWindow` |
| `render_settings_content` | method | 21314–22080 | 767 | — | `impl WorkspaceWindow` |
| `render_settings_overlay` | method | 22082–22223 | 142 | — | `impl WorkspaceWindow` |
| `render_sidebar` | method | 16508–16691 | 184 | — | `impl WorkspaceWindow` |
| `render_sidebar_filter` | method | 16303–16317 | 15 | — | `impl WorkspaceWindow` |
| `render_spotlight` | method | 20226–20708 | 483 | — | `impl WorkspaceWindow` |
| `render_spotlight_content_row` | method | 20119–20214 | 96 | — | `impl WorkspaceWindow` |
| `render_spotlight_row` | method | 20044–20117 | 74 | — | `impl WorkspaceWindow` |
| `render_spotlight_section_header` | method | 20216–20224 | 9 | — | `impl WorkspaceWindow` |
| `render_status` | method | 19809–19941 | 133 | — | `impl WorkspaceWindow` |
| `render_tabbar` | method | 18730–18994 | 265 | — | `impl WorkspaceWindow` |
| `render_topbar` | method | 18599–18728 | 130 | — | `impl WorkspaceWindow` |
| `render_tree` | method | 15053–15575 | 523 | — | `impl WorkspaceWindow` |
| `render_vault_switcher` | method | 20794–20980 | 187 | — | `impl WorkspaceWindow` |
| `render_vault_switcher_search_field` | method | 20710–20792 | 83 | — | `impl WorkspaceWindow` |
| `reobserve_external_existence_if_stale` | method | 8157–8190 | 34 | — | `impl WorkspaceWindow` |
| `reorder_activity_rail_item` | method | 16180–16206 | 27 | — | `impl WorkspaceWindow` |
| `replace_and_mark_text_in_range` | method | 22514–22608 | 95 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `replace_filter_text` | method | 7570–7585 | 16 | — | `impl WorkspaceWindow` |
| `replace_search_input_text` | method | 7790–7841 | 52 | — | `impl WorkspaceWindow` |
| `replace_text_in_range` | method | 22441–22512 | 72 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `replace_vault_switcher_text` | method | 7028–7075 | 48 | — | `impl WorkspaceWindow` |
| `request_animated_editor_scroll` | method | 9928–9939 | 12 | — | `impl WorkspaceWindow` |
| `request_animated_editor_scroll_centred` | method | 9970–9978 | 9 | — | `impl WorkspaceWindow` |
| `request_animated_editor_scroll_to_offset` | method | 9941–9968 | 28 | — | `impl WorkspaceWindow` |
| `request_close_other_tabs` | method | 13651–13668 | 18 | — | `impl WorkspaceWindow` |
| `request_close_tab` | method | 13765–13814 | 50 | — | `impl WorkspaceWindow` |
| `request_close_tabs` | method | 13682–13720 | 39 | — | `impl WorkspaceWindow` |
| `request_close_tabs_to_the_right` | method | 13670–13680 | 11 | — | `impl WorkspaceWindow` |
| `request_editor_scroll_tween` | method | 9980–9997 | 18 | — | `impl WorkspaceWindow` |
| `request_external_observation` | method | 4070–4086 | 17 | — | `impl WorkspaceWindow` |
| `request_flat_previews` | method | 14613–14704 | 92 | — | `impl WorkspaceWindow` |
| `request_outline_center` | method | 12038–12045 | 8 | — | `impl WorkspaceWindow` |
| `request_remove_external_entry` | method | 14899–14920 | 22 | — | `impl WorkspaceWindow` |
| `request_sidebar_reveal_for_active_file` | method | 14405–14429 | 25 | — | `impl WorkspaceWindow` |
| `request_vault_switch` | method | 11129–11220 | 92 | — | `impl WorkspaceWindow` |
| `reset_caret_blink` | method | 3249–3252 | 4 | — | `impl WorkspaceWindow` |
| `reset_minimap_for_navigation` | method | 9425–9433 | 9 | — | `impl WorkspaceWindow` |
| `restore_active_view_state` | method | 5045–5093 | 49 | — | `impl WorkspaceWindow` |
| `restore_pending_flat_scroll` | method | 14720–14732 | 13 | — | `impl WorkspaceWindow` |
| `restore_pending_tree_scroll` | method | 14706–14718 | 13 | — | `impl WorkspaceWindow` |
| `revalidate_active_document_on_activation` | method | 4088–4111 | 24 | — | `impl WorkspaceWindow` |
| `revalidate_loaded_documents_from_hints` | method | 4163–4197 | 35 | — | `impl WorkspaceWindow` |
| `reveal_active_caret` | method | 5992–6093 | 102 | — | `impl WorkspaceWindow` |
| `reveal_editor_source_offset` | method | 9092–9117 | 26 | — | `impl WorkspaceWindow` |
| `reveal_in_file_manager` | method | 6880–6895 | 16 | — | `impl WorkspaceWindow` |
| `reveal_pending_flat_file` | method | 14576–14596 | 21 | — | `impl WorkspaceWindow` |
| `reveal_pending_tree_file` | method | 14554–14574 | 21 | — | `impl WorkspaceWindow` |
| `reveal_search_results_page_when_visible` | method | 17915–17942 | 28 | — | `impl WorkspaceWindow` |
| `reveal_selected_search_result` | method | 17961–17978 | 18 | — | `impl WorkspaceWindow` |
| `reveal_spoken_document` | method | 3383–3414 | 32 | — | `impl WorkspaceWindow` |
| `rewrite_vault_metadata_path_prefix` | method | 11389–11427 | 39 | — | `impl WorkspaceWindow` |
| `right_pane_content` | method | 16826–16830 | 5 | — | `impl WorkspaceWindow` |
| `right_pane_mode_button` | method | 17123–17151 | 29 | — | `impl WorkspaceWindow` |
| `right_pane_outline` | method | 16832–16878 | 47 | — | `impl WorkspaceWindow` |
| `right_pane_resize_owns_cursor` | method | 12073–12077 | 5 | — | `impl WorkspaceWindow` |
| `right_pane_visible` | method | 12002–12011 | 10 | — | `impl WorkspaceWindow` |
| `save_copy` | method | 14038–14070 | 33 | — | `impl WorkspaceWindow` |
| `schedule_decorations_write` | method | 14219–14228 | 10 | — | `impl WorkspaceWindow` |
| `schedule_session_write` | method | 14139–14146 | 8 | — | `impl WorkspaceWindow` |
| `scroll_editor_from_minimap_wheel` | method | 10079–10105 | 27 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_bottom` | method | 19439–19468 | 30 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_list_offset` | method | 9719–9740 | 22 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_source_line` | method | 9699–9717 | 19 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_source_line_centred` | method | 9742–9770 | 29 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_top` | method | 19347–19415 | 69 | — | `impl WorkspaceWindow` |
| `scrollbar_metrics` | method | 12380–12551 | 172 | — | `impl WorkspaceWindow` |
| `scrollbar_track_progress` | method | 10559–10572 | 14 | — | `impl WorkspaceWindow` |
| `search_accepts_platform_input` | method | 7173–7175 | 3 | — | `impl WorkspaceWindow` |
| `search_as_typed` | method | 8037–8050 | 14 | — | `impl WorkspaceWindow` |
| `search_captures_keyboard` | method | 7177–7186 | 10 | — | `impl WorkspaceWindow` |
| `search_helpers` | mod | 630–630 | 1 | — | — |
| `search_helpers::*` | use | 631–631 | 1 | — | `search_helpers` |
| `search_input_adjacent_caret_utf16` | method | 7698–7715 | 18 | — | `impl WorkspaceWindow` |
| `search_input_caret_utf16` | method | 7196–7208 | 13 | — | `impl WorkspaceWindow` |
| `search_input_selected_text` | method | 13380–13388 | 9 | — | `impl WorkspaceWindow` |
| `search_input_utf16_for_point` | method | 7219–7242 | 24 | — | `impl WorkspaceWindow` |
| `search_input_word_utf16` | method | 7287–7294 | 8 | — | `impl WorkspaceWindow` |
| `search_options_changed` | method | 8068–8084 | 17 | — | `impl WorkspaceWindow` |
| `search_query_mutated` | method | 7760–7776 | 17 | — | `impl WorkspaceWindow` |
| `select_all_editor` | method | 13475–13490 | 16 | — | `impl WorkspaceWindow` |
| `select_all_filter` | method | 7693–7696 | 4 | — | `impl WorkspaceWindow` |
| `select_all_rename` | method | 6388–6395 | 8 | — | `impl WorkspaceWindow` |
| `select_all_search_input` | method | 13414–13420 | 7 | — | `impl WorkspaceWindow` |
| `select_all_vault_switcher` | method | 13372–13378 | 7 | — | `impl WorkspaceWindow` |
| `selected_text_range` | method | 22310–22375 | 66 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `set_editor_font_size` | method | 9286–9301 | 16 | — | `impl WorkspaceWindow` |
| `set_font_family` | method | 21011–21026 | 16 | — | `impl WorkspaceWindow` |
| `set_right_pane_mode` | method | 12047–12061 | 15 | — | `impl WorkspaceWindow` |
| `set_right_pane_visible` | method | 12018–12036 | 19 | — | `impl WorkspaceWindow` |
| `set_search_input_selection` | method | 7210–7217 | 8 | — | `impl WorkspaceWindow` |
| `set_sidebar_sort` | method | 11823–11855 | 33 | — | `impl WorkspaceWindow` |
| `set_sidebar_visible` | method | 11762–11770 | 9 | — | `impl WorkspaceWindow` |
| `set_tab_color` | method | 13740–13760 | 21 | — | `impl WorkspaceWindow` |
| `set_tab_drag_hover` | method | 16249–16274 | 26 | pub(super) | `impl WorkspaceWindow` |
| `set_tree_label` | method | 14294–14307 | 14 | — | `impl WorkspaceWindow` |
| `set_vault_switcher_selection` | method | 7019–7026 | 8 | — | `impl WorkspaceWindow` |
| `settings` | mod | 849–849 | 1 | — | — |
| `settings::SettingsWindow` | use | 850–850 | 1 | pub | `settings` |
| `settings_button` | method | 21224–21248 | 25 | — | `impl WorkspaceWindow` |
| `settings_font_button` | method | 21040–21080 | 41 | — | `impl WorkspaceWindow` |
| `settings_nav_item` | method | 21250–21278 | 29 | — | `impl WorkspaceWindow` |
| `settings_row` | method | 21280–21312 | 33 | — | `impl WorkspaceWindow` |
| `settle_editor_page_history` | method | 10506–10523 | 18 | — | `impl WorkspaceWindow` |
| `shell_policy` | mod | 2476–2476 | 1 | — | — |
| `shell_policy::ShellNoticeDeduper` | use | 2477–2477 | 1 | — | `shell_policy` |
| `show_file_tree` | method | 11772–11787 | 16 | — | `impl WorkspaceWindow` |
| `show_flat_files` | method | 11789–11795 | 7 | — | `impl WorkspaceWindow` |
| `show_notice` | method | 3254–3259 | 6 | — | `impl WorkspaceWindow` |
| `show_read_only_edit_notice` | method | 9407–9423 | 17 | — | `impl WorkspaceWindow` |
| `sidebar_filter_folded` | method | 7404–7414 | 11 | — | `impl WorkspaceWindow` |
| `sidebar_follow_button` | method | 17194–17222 | 29 | — | `impl WorkspaceWindow` |
| `sidebar_resize_owns_cursor` | method | 11967–11977 | 11 | — | `impl WorkspaceWindow` |
| `sidebar_settings_button` | method | 17319–17341 | 23 | — | `impl WorkspaceWindow` |
| `source` | method | 983–990 | 8 | — | `impl FileOperationKind` |
| `spawn_create` | method | 13880–13884 | 5 | — | `impl WorkspaceWindow` |
| `spawn_create_with_parent` | method | 13896–13973 | 78 | — | `impl WorkspaceWindow` |
| `spawn_external_export` | method | 13016–13019 | 4 | — | `impl WorkspaceWindow` |
| `spawn_external_export_target` | method | 12974–13014 | 41 | — | `impl WorkspaceWindow` |
| `spawn_external_reconcile` | method | 14804–14818 | 15 | — | `impl WorkspaceWindow` |
| `spawn_file_operation` | method | 6687–6800 | 114 | — | `impl WorkspaceWindow` |
| `spawn_import_external_paths` | method | 3325–3373 | 49 | — | `impl WorkspaceWindow` |
| `spawn_open_note` | method | 4865–4868 | 4 | — | `impl WorkspaceWindow` |
| `spawn_workspace_switch` | method | 11250–11324 | 75 | — | `impl WorkspaceWindow` |
| `spellcheck` | mod | 2466–2466 | 1 | — | — |
| `spelling` | mod | 2470–2470 | 1 | — | — |
| `spoken_row_extent` | method | 1105–1157 | 53 | — | `impl EditorTextLayout` |
| `start_pending_editor_scroll_tween` | method | 9999–10077 | 79 | — | `impl WorkspaceWindow` |
| `starts_a_wrapped_row` | method | 1065–1086 | 22 | — | `impl EditorTextLayout` |
| `status_bar_inset` | method | 19793–19807 | 15 | — | `impl WorkspaceWindow` |
| `status_right_pane_toggle` | method | 17153–17192 | 40 | — | `impl WorkspaceWindow` |
| `status_sidebar_toggle` | method | 17700–17736 | 37 | — | `impl WorkspaceWindow` |
| `std::{cell::{Cell, RefCell}, collections::{BTreeSet, HashMa…` | use | 144–153 | 10 | — | `std::{cell::{Cell, RefCell}, collections::{BTreeSet, HashMap, HashSet, VecDeque}, ops::Range, path::PathBuf, rc::Rc, sync::Arc, thread, time` |
| `step_editor_font_size` | method | 9276–9284 | 9 | — | `impl WorkspaceWindow` |
| `stop_editor_drag_autoscroll` | method | 5389–5391 | 3 | — | `impl WorkspaceWindow` |
| `sync_editor_focus_mode_panels` | method | 19036–19061 | 26 | — | `impl WorkspaceWindow` |
| `sync_editor_list` | method | 19229–19345 | 117 | — | `impl WorkspaceWindow` |
| `sync_editor_top_anchor` | method | 9908–9913 | 6 | — | `impl WorkspaceWindow` |
| `sync_flat_list_rows` | method | 14344–14376 | 33 | — | `impl WorkspaceWindow` |
| `sync_media_session` | method | 3467–3524 | 58 | — | `impl WorkspaceWindow` |
| `sync_outline_list_rows` | method | 17017–17060 | 44 | — | `impl WorkspaceWindow` |
| `sync_read_aloud_proxy` | method | 7353–7361 | 9 | — | `impl WorkspaceWindow` |
| `sync_reveal_to_active_cursor` | method | 5833–5850 | 18 | — | `impl WorkspaceWindow` |
| `sync_search_results_list` | method | 17944–17959 | 16 | — | `impl WorkspaceWindow` |
| `sync_session_model` | method | 14116–14137 | 22 | — | `impl WorkspaceWindow` |
| `sync_tree_list_rows` | method | 14309–14342 | 34 | — | `impl WorkspaceWindow` |
| `tab_insertion_before` | method | 16237–16247 | 11 | — | `impl WorkspaceWindow` |
| `table_layout` | mod | 22780–22780 | 1 | — | — |
| `table_layout::*` | use | 22781–22781 | 1 | — | `table_layout` |
| `tests` | mod | 23892–23893 | 2 | — | — |
| `text` | method | 1361–1369 | 9 | — | `impl PendingEditorBlockLayout` |
| `text_for_range` | method | 22258–22308 | 51 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `text_measure` | mod | 689–689 | 1 | — | — |
| `text_measure::*` | use | 690–690 | 1 | — | `text_measure` |
| `text_utf16` | mod | 23826–23826 | 1 | pub(crate) | — |
| `text_utf16::*` | use | 23827–23827 | 1 | — | `text_utf16` |
| `tick` | method | 2929–3247 | 319 | — | `impl WorkspaceWindow` |
| `tick_editor_drag_autoscroll` | method | 5353–5387 | 35 | — | `impl WorkspaceWindow` |
| `title` | method | 787–799 | 13 | — | `impl SettingsSection` |
| `title` | method | 839–846 | 8 | — | `impl FontSettingTarget` |
| `toggle_editor_focus_mode` | method | 19063–19101 | 39 | — | `impl WorkspaceWindow` |
| `toggle_editor_width_mode` | method | 9365–9378 | 14 | — | `impl WorkspaceWindow` |
| `toggle_loose_search` | method | 8086–8091 | 6 | — | `impl WorkspaceWindow` |
| `toggle_read_only_mode` | method | 9342–9363 | 22 | — | `impl WorkspaceWindow` |
| `toggle_reading_mode` | method | 9303–9322 | 20 | — | `impl WorkspaceWindow` |
| `toggle_regex_search` | method | 8093–8096 | 4 | — | `impl WorkspaceWindow` |
| `toggle_right_pane` | method | 12013–12016 | 4 | — | `impl WorkspaceWindow` |
| `toggle_search_case` | method | 8098–8101 | 4 | — | `impl WorkspaceWindow` |
| `toggle_search_whole_word` | method | 8103–8106 | 4 | — | `impl WorkspaceWindow` |
| `toggle_show_markdown_source` | method | 9324–9340 | 17 | — | `impl WorkspaceWindow` |
| `toggle_sidebar` | method | 11857–11859 | 3 | — | `impl WorkspaceWindow` |
| `toggle_sidebar_follow_active` | method | 14531–14552 | 22 | — | `impl WorkspaceWindow` |
| `toggle_tab_lock` | method | 13722–13738 | 17 | — | `impl WorkspaceWindow` |
| `toggle_task_checkbox_at` | method | 5159–5190 | 32 | — | `impl WorkspaceWindow` |
| `toggle_tree_folder` | method | 5127–5140 | 14 | — | `impl WorkspaceWindow` |
| `toggle_vault_switcher` | method | 11874–11890 | 17 | — | `impl WorkspaceWindow` |
| `top_vault_selector` | method | 17639–17698 | 60 | — | `impl WorkspaceWindow` |
| `tree_sort_button` | method | 17224–17253 | 30 | — | `impl WorkspaceWindow` |
| `typography_generation` | method | 1788–1808 | 21 | — | `impl EditorSurface` |
| `ui_scale` | mod | 23842–23842 | 1 | — | — |
| `ui_scale::*` | use | 23843–23843 | 1 | — | `ui_scale` |
| `unmark_text` | method | 22416–22439 | 24 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `update_activity_rail_drag` | method | 16134–16150 | 17 | — | `impl WorkspaceWindow` |
| `update_editor_drag_autoscroll` | method | 5312–5351 | 40 | — | `impl WorkspaceWindow` |
| `update_filter_drag` | method | 7533–7555 | 23 | — | `impl WorkspaceWindow` |
| `update_minimap_drag` | method | 10658–10702 | 45 | — | `impl WorkspaceWindow` |
| `update_right_pane_resize` | method | 12079–12093 | 15 | — | `impl WorkspaceWindow` |
| `update_scrollbar_drag` | method | 12792–12821 | 30 | — | `impl WorkspaceWindow` |
| `update_search_input_drag` | method | 7296–7316 | 21 | — | `impl WorkspaceWindow` |
| `update_sidebar_resize` | method | 11979–11991 | 13 | — | `impl WorkspaceWindow` |
| `update_tab_drag` | method | 16218–16235 | 18 | — | `impl WorkspaceWindow` |
| `update_tree_drag` | method | 11592–11608 | 17 | — | `impl WorkspaceWindow` |
| `vault_display_name` | method | 3416–3425 | 10 | — | `impl WorkspaceWindow` |
| `vault_paths` | mod | 23889–23889 | 1 | — | — |
| `vault_paths::*` | use | 23890–23890 | 1 | — | `vault_paths` |
| `vault_switcher_accepts_platform_input` | method | 6993–6995 | 3 | — | `impl WorkspaceWindow` |
| `vault_switcher_caret_utf16` | method | 7005–7017 | 13 | — | `impl WorkspaceWindow` |
| `vault_switcher_selected_text` | method | 13331–13340 | 10 | — | `impl WorkspaceWindow` |
| `zoom_shortcut_targets_editor` | method | 9244–9274 | 31 | — | `impl WorkspaceWindow` |

</details>

<a id="f0-regen"></a>

### How to regenerate

```sh
# from the repository root
tools/rust-file-map/target/debug/rust-file-map crates/app/src/ui/window/mod.rs -o docs/working/inkvault-iteration-77-window-mod-rs-map.md
```

The tool parses with `syn` (the full grammar, not a regex), prints the document to stdout,
and can write it with `-o`. Redirect it over this file to refresh the map after a refactor.

```sh
cargo run --quiet --manifest-path tools/rust-file-map/Cargo.toml -- \
    `crates/app/src/ui/window/mod.rs` -o `crates/app/src/ui/window/mod.rs`.map.md
```

Useful flags: `--max-rows N` (0 = unlimited) for the ranking tables, `--docs` for the
doc-comment appendix, `--no-graph` to skip the call-graph sections, `--title T` for the
heading, and several files at once for an aggregate view.

