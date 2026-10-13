# Rust file map

Generated from the parsed syntax tree, not by reading the file. Every line number
is 1-based and inclusive, and comes from the token spans of the AST. Regenerate with
the command in [How to regenerate](#f0-regen); the map goes stale as the file changes.

```text
tools/rust-file-map/target/debug/rust-file-map crates/app/src/ui/window/mod.rs -o docs/working/inkvault-iteration-70-window-mod-rs-map.md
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
| `crates/app/src/ui/window/mod.rs` | 25248 | 268 | 854 | 587 | 3 | 5 | `6a5bd18` (dirty) |

<a id="aggregate"></a>

## Aggregate

_One file — see [Summary by kind](#f0-summary) below._

<a id="f0"></a>

## File 1 — `crates/app/src/ui/window/mod.rs`

<a id="f0-overview"></a>

### Overview

| Metric | Value |
| --- | --- |
| Lines | 25248 |
| Bytes | 1147655 (1120.8 KiB) |
| Top-level items | 268 |
| Items (nested included) | 854 |
| Functions & methods | 587 |
| Free functions | 1 — 1 top-level, 0 declared inside a body |
| Impl blocks | 12 |
| Trait impls | 5 |
| Types | 63 |
| Traits | 0 |
| Tests | 0 in 3 test module(s) |
| Doc coverage | 266 / 825 (32.2%) |
| Unsafe | 0 fn(s), 0 block(s) |
| Panic sites | 3 in production code, 0 in tests (0 todo) |
| Deepest item nesting | 1 |
| Parsed from commit | `6a5bd18` |
| Working tree | dirty — the map describes the working copy, not the commit |
| Largest item | `impl WorkspaceWindow` — 21251 lines |

**Largest containers** (impls, modules, traits, types — anything that holds items)

| Container | Kind | Lines | Len | % file | Members |
| --- | --- | --- | ---: | ---: | ---: |
| `impl WorkspaceWindow` | impl | 2349–23599 | 21251 | 84.2% | 539 items |
| `impl Render for EditorSurface` | trait impl | 24161–24926 | 766 | 3.0% | 1 items |
| `impl EntityInputHandler for WorkspaceWindow` | trait impl | 23632–24147 | 516 | 2.0% | 8 items |
| `WorkspaceWindow` | struct | 1938–2330 | 393 | 1.6% | 187 members |
| `impl Render for WorkspaceWindow` | trait impl | 24928–25167 | 240 | 1.0% | 1 items |
| `impl EditorTextLayout` | impl | 1000–1237 | 238 | 0.9% | 9 items |
| `impl EditorSurface` | impl | 1710–1802 | 93 | 0.4% | 4 items |
| `impl EditorPreparedBlockCache` | impl | 1477–1547 | 71 | 0.3% | 4 items |
| `impl EditorShapedLineCache` | impl | 1549–1616 | 68 | 0.3% | 4 items |
| `impl EditorNumberShapeCache` | impl | 1618–1685 | 68 | 0.3% | 4 items |
| `impl SettingsSection` | impl | 782–821 | 40 | 0.2% | 3 items |
| `EditorScrollRequest` | struct | 1843–1877 | 35 | 0.1% | 5 members |

<a id="f0-summary"></a>

### Summary by kind

| Kind | Count | Lines | % file |
| --- | ---: | ---: | ---: |
| fn | 1 | 15 | 0.1% |
| method | 586 | 22862 | 90.5% |
| struct | 48 | 810 | 3.2% |
| enum | 15 | 143 | 0.6% |
| type alias | 2 | 14 | 0.1% |
| impl | 12 | 21907 | 86.8% |
| trait impl | 5 | 1557 | 6.2% |
| const | 128 | 426 | 1.7% |
| mod | 28 | 31 | 0.1% |
| use | 29 | 173 | 0.7% |

Lines are summed per item's own span, so a container's lines are also counted in the
lines of the items it holds — the columns do not add up to the file size.

- **Functions**: 587 — `&self` 168, `&mut self` 408, `self` 3, no receiver 8, `async` 0
- **Visibility**: 4 `pub`, 1 restricted (`pub(crate)`/`pub(super)`/`pub(in …)`), 849 private
- **Tests**: 0 covering 0 lines (0.0%) of the file
- **Documentation**: 266 / 825 (32.2%) of documentable items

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
   304–304          1  mod           —            caption                                                          
   305–305          1  use           —            caption::*                                                       
   307–307          1  const         —            TABBAR_HEIGHT                                                    
   309–314          6  const         —            STATUS_BAR_HEIGHT                                                
   316–321          6  const         —            RAIL_BUTTON_SIZE                                                 
   322–322          1  const         —            RAIL_ICON_SIZE                                                   
   323–323          1  const         —            RAIL_ITEM_GAP                                                    
   324–324          1  const         —            RAIL_HORIZONTAL_PADDING                                          
   326–331          6  const         —            RAIL_SECTION_DIVIDER_WIDTH                                       
   332–332          1  const         —            RAIL_SECTION_DIVIDER_HEIGHT                                      
   333–333          1  const         —            RAIL_SECTION_DIVIDER_ALPHA                                       
   335–348         14  const         —            MAX_ACTIVITY_RAIL_PLUGIN_MODES                                   
   349–349          1  const         —            ACTIVITY_RAIL_INLINE_PLUGIN_MODES                                
   351–356          6  const         —            ACTIVITY_RAIL_OVERFLOW_COLUMNS                                   
   358–363          6  type alias    —            ActivityRailPluginEntry                                          
   365–365          1  mod           —            chrome_helpers                                                   
   366–366          1  use           —            chrome_helpers::*                                                
   368–373          6  const         —            TOP_CHROME_COLLAPSED_WIDTH                                       
   375–381          7  const         —            SEARCH_MIN_INDEXED_QUERY_CHARS                                   
   382–382          1  const         —            GIT_HISTORY_POPUP_GAP                                            
   383–383          1  const         —            EDITOR_SCROLL_FALLBACK_ROW_HEIGHT                                
   388–388          1  const         —            EDITOR_DRAG_AUTOSCROLL_BAND                                      
   389–389          1  const         —            EDITOR_DRAG_AUTOSCROLL_MAX_STEP                                  
   390–390          1  const         —            EDITOR_DRAG_AUTOSCROLL_TICK                                      
   394–394          1  const         —            EDITOR_LIST_OVERDRAW_PX                                          
   398–398          1  const         —            EDITOR_PREPARED_BLOCK_CACHE_LIMIT                                
   399–399          1  const         —            EDITOR_SHAPED_LINE_CACHE_LIMIT                                   
   400–400          1  const         —            EDITOR_NUMBER_SHAPE_CACHE_LIMIT                                  
   401–403          3  const         —            EDITOR_TABLE_METRICS_CACHE_LIMIT                                 
   404–405          2  const         —            TABLE_CELL_PADDING_X                                             
   406–407          2  const         —            TABLE_CELL_RULE_WIDTH                                            
   408–409          2  const         —            TABLE_ROW_EDGE_WIDTH                                             
   410–410          1  const         —            TRANSFORM_PREVIEW_OVERDRAW_PX                                    
   411–411          1  const         —            GIT_STATUS_DELAY                                                 
   412–412          1  const         —            GIT_CHANGES_REFRESH_INTERVAL                                     
   413–413          1  const         —            GIT_HISTORY_LIMIT                                                
   414–414          1  const         —            MINIMAP_UPDATE_DELAY                                             
   415–415          1  const         —            MINIMAP_RETRY_DELAY                                              
   416–416          1  const         —            MINIMAP_AUTO_LINE_THRESHOLD                                      
   417–417          1  const         —            MINIMAP_WHEEL_LINE_PX                                            
   418–418          1  const         —            MINIMAP_WHEEL_SCROLL_MULTIPLIER                                  
   419–419          1  const         —            MINIMAP_DRAG_THRESHOLD_PX                                        
   420–420          1  const         —            SCROLL_TO_TOP_FRAMES                                             
   421–421          1  const         —            SCROLL_TO_TOP_FRAME                                              
   422–431         10  const         —            EDITOR_SCROLL_TWEEN_FRAMES                                       
   432–432          1  const         —            EDITOR_SCROLL_TWEEN_FRAME                                        
   433–447         15  const         —            PAGE_SCROLL_OVERLAP_LINES                                        
   448–450          3  const         —            PAGE_SCROLL_HISTORY_LIMIT                                        
   451–451          1  const         —            BASE_REM_SIZE                                                    
   452–452          1  const         —            UI_ZOOM_STEP                                                     
   453–454          2  const         —            EDITOR_FONT_SIZE_STEP                                            
   455–457          3  const         —            EDITOR_FONT_SIZE_MIN                                             
   458–458          1  const         —            EDITOR_FONT_SIZE_MAX                                             
   459–461          3  const         —            FIND_FIELD_FONT_BASE                                             
   463–469          7  const         —            FIND_BAR_STANDARD_WIDTH                                          
   470–474          5  const         —            FIND_BAR_MIN_WIDTH                                               
   475–476          2  const         —            FIND_BAR_EDGE_INSET                                              
   477–484          8  const         —            FIND_BAR_WIDEN_STRIP_WIDTH                                       
   485–489          5  const         —            FIND_BAR_CONTROL_SIZE                                            
   490–491          2  const         —            FIND_BAR_OPTION_SIZE                                             
   492–498          7  const         —            FIND_BAR_OPTIONS_WIDTH                                           
   499–500          2  const         —            FIND_BAR_GAP                                                     
   501–503          3  const         —            FIND_BAR_OPTION_GAP                                              
   504–508          5  const         —            FIND_BAR_ACTION_WIDTH                                            
   509–510          2  const         —            FIND_BAR_FIELD_COLUMN                                            
   511–533         23  const         —            FIND_BAR_COLUMNS                                                 
   535–540          6  const         —            FIND_BAR_ALL_WIDTH                                               
   542–547          6  const         —            _                                                                
   549–550          2  const         —            FIND_EVENT_TTL                                                   
   552–557          6  const         —            FIND_EVENT_FADE                                                  
   559–564          6  const         —            FIND_COUNT_ALPHA                                                 
   565–565          1  const         —            FIND_COUNT_EMPTY_ALPHA                                           
   566–566          1  const         —            FIND_EVENT_ALPHA                                                 
   568–575          8  const         —            FIND_REGEX_METACHARACTERS                                        
   577–582          6  const         —            FIND_END_OF_MATCHES_NOTICE                                       
   583–583          1  const         —            FIND_START_OF_MATCHES_NOTICE                                     
   584–590          7  const         —            FIND_COUNT_PENDING_LABEL                                         
   591–593          3  const         —            FIND_NO_MORE_BELOW                                               
   594–594          1  const         —            FIND_NO_MORE_ABOVE                                               
   596–600          5  const         —            FIND_MATCH_OUTLINE_WIDTH                                         
   601–606          6  const         —            FIND_MATCH_CORNER_RADIUS                                         
   608–613          6  const         —            TOOLTIP_PREVIEW_LINE_CHARS                                       
   615–615          1  mod           —            search_helpers                                                   
   616–616          1  use           —            search_helpers::*                                                
   618–618          1  mod           —            editor_page_math                                                 
   619–619          1  use           —            editor_page_math::*                                              
   621–627          7  const         —            SPINNER_GLYPH_STEP                                               
   629–637          9  const         —            TREE_LABEL_OPTIONS                                               
   639–646          8  const         —            TAB_LABEL_TINT_ALPHA                                             
   647–647          1  const         —            TAB_LABEL_TINT_ALPHA_ACTIVE                                      
   649–649          1  mod           —            fmt                                                              
   650–650          1  use           —            fmt::*                                                           
   652–652          1  mod           —            external_flat                                                    
   653–653          1  use           —            external_flat::*                                                 
   655–667         13  struct        —            FlatPreviewEntry                                                 
   669–669          1  mod           —            text_measure                                                     
   670–670          1  use           —            text_measure::*                                                  
   672–672          1  mod           —            landing                                                          
   673–673          1  use           pub          landing::LandingWindow                                           
   675–680          6  enum          —            RenameSurface                                                    
   682–693         12  struct        —            RenameEdit                                                       
   695–700          6  struct        —            ExpectedSelfRename                                               
   702–721         20  struct        —            PendingRenamePreview                                             
   723–734         12  struct        —            PendingGitRenameDecision                                         
   736–742          7  struct        —            GitRenameInFlight                                                
   744–744          1  mod           —            overlays                                                         
   745–745          1  use           —            overlays::*                                                      
   747–751          5  struct        —            PendingSpellSuggestion                                           
   753–762         10  struct        —            SpellSuggestionMenu                                              
   764–768          5  enum          —            NavigationDisposition                                            
   770–780         11  enum          —            SettingsSection                                                  
   782–821         40  impl          —            impl SettingsSection                                             → [impl](#f0-at-782)
   823–829          7  enum          —            FontSettingTarget                                                
   831–840         10  impl          —            impl FontSettingTarget                                           → [impl](#f0-at-831)
   842–842          1  mod           —            settings                                                         
   843–843          1  use           pub          settings::SettingsWindow                                         
   845–859         15  fn            —            plugin_manifest_color                                            
   861–869          9  enum          —            ScrollbarKind                                                    
   871–875          5  struct        —            ScrollbarDrag                                                    
   877–884          8  struct        —            MinimapPointerGesture                                            
   886–890          5  enum          —            SidebarFileView                                                  
   892–897          6  enum          —            SidebarPanelMode                                                 
   899–905          7  struct        —            TreeDragState                                                    
   907–911          5  enum          —            ActivityRailSection                                              
   913–917          5  struct        —            ActivityRailItem                                                 
   919–924          6  struct        —            ActivityRailDragState                                            
   926–933          8  type alias    —            SidebarFilterState                                               
   935–953         19  enum          —            FileOperationKind                                                
   955–973         19  impl          —            impl FileOperationKind                                           → [impl](#f0-at-955)
   975–979          5  struct        —            PendingFileOperation                                             
   981–985          5  struct        —            PendingVaultSwitch                                               
   987–992          6  struct        —            EditorShapedLineLayout                                           
   994–998          5  enum          —            EditorTextLayout                                                 
  1000–1237       238  impl          —            impl EditorTextLayout                                            → [impl](#f0-at-1000)
  1239–1250        12  struct        —            EditorBlockLayout                                                
  1252–1256         5  impl          —            impl EditorBlockLayout                                           → [impl](#f0-at-1252)
  1258–1258         1  mod           —            editor_shaping                                                   
  1259–1259         1  use           —            editor_shaping::*                                                
  1261–1276        16  struct        —            EditorPointerRowLayout                                           
  1278–1285         8  struct        —            EditorPointerCellLayout                                          
  1287–1298        12  struct        —            EditorDragAutoscroll                                             
  1300–1312        13  struct        —            PendingEditorBlockLayout                                         
  1314–1324        11  impl          —            impl PendingEditorBlockLayout                                    → [impl](#f0-at-1314)
  1326–1332         7  struct        —            PendingTransformPreview                                          
  1334–1338         5  struct        —            PluginCommandChoice                                              
  1340–1350        11  struct        —            PluginCommandPicker                                              
  1352–1358         7  struct        —            EditorFontMetricsCache                                           
  1360–1367         8  struct        —            EditorPreparedBlockKey                                           
  1369–1372         4  struct        —            EditorPreparedBlockCacheEntry                                    
  1374–1379         6  struct        —            EditorPreparedBlockCache                                         
  1381–1385         5  struct        —            EditorShapedLineKey                                              
  1387–1390         4  struct        —            EditorShapedLineCacheEntry                                       
  1392–1397         6  struct        —            EditorShapedLineCache                                            
  1399–1404         6  struct        —            EditorNumberShapeKey                                             
  1406–1409         4  struct        —            EditorNumberShapeCacheEntry                                      
  1411–1416         6  struct        —            EditorNumberShapeCache                                           
  1418–1423         6  struct        —            EditorTableMetrics                                               
  1425–1429         5  struct        —            EditorTableMetricsEntry                                          
  1431–1441        11  struct        —            EditorTableMetricsCache                                          
  1443–1475        33  impl          —            impl EditorTableMetricsCache                                     → [impl](#f0-at-1443)
  1477–1547        71  impl          —            impl EditorPreparedBlockCache                                    → [impl](#f0-at-1477)
  1549–1616        68  impl          —            impl EditorShapedLineCache                                       → [impl](#f0-at-1549)
  1618–1685        68  impl          —            impl EditorNumberShapeCache                                      → [impl](#f0-at-1618)
  1687–1694         8  struct        —            EditorTypographySignature                                        
  1696–1708        13  struct        —            EditorSurface                                                    
  1710–1802        93  impl          —            impl EditorSurface                                               → [impl](#f0-at-1710)
  1804–1811         8  struct        —            TreeProjectionCache                                              
  1813–1818         6  struct        —            QueuedTtsRender                                                  
  1820–1824         5  struct        —            PendingTtsConsent                                                
  1826–1833         8  enum          —            PendingTtsAction                                                 
  1835–1841         7  struct        —            PendingReadAloudDocumentChange                                   
  1843–1877        35  struct        —            EditorScrollRequest                                              
  1879–1896        18  enum          —            EditorPageTurn                                                   
  1898–1909        12  struct        —            CodeCopyConfirmation                                             
  1911–1912         2  const         —            CODE_COPY_CONFIRMATION_TTL                                       
  1914–1919         6  const         —            CODE_COPY_CONTROL_MIN_WIDTH                                      
  1921–1936        16  struct        —            ReplaceUndoReveal                                                
  1938–2330       393  struct        pub          WorkspaceWindow                                                  
  2332–2341        10  enum          —            LinkDestination                                                  
  2343–2343         1  mod           —            plugins                                                          
  2345–2345         1  mod           —            git                                                              
  2347–2347         1  mod           —            read_aloud                                                       
  2349–23599    21251  impl          —            impl WorkspaceWindow                                             → [impl](#f0-at-2349)
 23601–23630       30  trait impl    —            impl Drop for WorkspaceWindow                                    → [impl](#f0-at-23601)
 23632–24147      516  trait impl    —            impl EntityInputHandler for WorkspaceWindow                      → [impl](#f0-at-23632)
 24149–24153        5  trait impl    —            impl Focusable for WorkspaceWindow                               → [impl](#f0-at-24149)
 24155–24155        1  mod           —            table_layout                                                     
 24156–24156        1  use           —            table_layout::*                                                  
 24158–24158        1  mod           —            editor_render                                                    
 24159–24159        1  use           —            editor_render::*                                                 
 24161–24926      766  trait impl    —            impl Render for EditorSurface                                    → [impl](#f0-at-24161)
 24928–25167      240  trait impl    —            impl Render for WorkspaceWindow                                  → [impl](#f0-at-24928)
 25169–25169        1  mod           —            find_helpers                                                     
 25170–25170        1  use           —            find_helpers::*                                                  
 25172–25172        1  mod           —            editor_pointer                                                   
 25173–25173        1  use           —            editor_pointer::*                                                
 25175–25175        1  mod           pub(crate)   text_utf16                                                       
 25176–25176        1  use           —            text_utf16::*                                                    
 25178–25178        1  mod           —            rename_helpers                                                   
 25179–25179        1  use           —            rename_helpers::*                                                
 25181–25186        6  enum          —            RenameWordClass                                                  
 25188–25188        1  mod           —            editor_scroll                                                    
 25189–25189        1  use           —            editor_scroll::*                                                 
 25191–25191        1  mod           —            ui_scale                                                         
 25192–25192        1  use           —            ui_scale::*                                                      
 25194–25194        1  mod           —            read_aloud_helpers                                               
 25195–25195        1  use           —            read_aloud_helpers::*                                            
 25197–25209       13  struct        —            EditorScrollbarFrameUnits                                        
 25211–25233       23  enum          —            EditorPositionAuthority                                          
 25235–25235        1  mod           —            lifecycle_helpers                                                
 25236–25236        1  use           —            lifecycle_helpers::*                                             
 25238–25238        1  mod           —            vault_paths                                                      
 25239–25239        1  use           —            vault_paths::*                                                   
 25241–25242        2  mod           —            tests                                                            → [tests](#f0-tests)
 25244–25245        2  mod           —            iteration33_table_layout_tests                                   → [tests](#f0-tests)
 25247–25248        2  mod           —            iteration27_rename_tests                                         → [tests](#f0-tests)
```

<a id="f0-impls"></a>

### Impls

| Impl | Kind | Lines | Len | % file | Items | Fns |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| [`impl SettingsSection`](#f0-at-782) | impl | 782–821 | 40 | 0.2% | 3 | 3 |
| [`impl FontSettingTarget`](#f0-at-831) | impl | 831–840 | 10 | 0.0% | 1 | 1 |
| [`impl FileOperationKind`](#f0-at-955) | impl | 955–973 | 19 | 0.1% | 2 | 2 |
| [`impl EditorTextLayout`](#f0-at-1000) | impl | 1000–1237 | 238 | 0.9% | 9 | 9 |
| [`impl EditorBlockLayout`](#f0-at-1252) | impl | 1252–1256 | 5 | 0.0% | 1 | 1 |
| [`impl PendingEditorBlockLayout`](#f0-at-1314) | impl | 1314–1324 | 11 | 0.0% | 1 | 1 |
| [`impl EditorTableMetricsCache`](#f0-at-1443) | impl | 1443–1475 | 33 | 0.1% | 2 | 2 |
| [`impl EditorPreparedBlockCache`](#f0-at-1477) | impl | 1477–1547 | 71 | 0.3% | 4 | 4 |
| [`impl EditorShapedLineCache`](#f0-at-1549) | impl | 1549–1616 | 68 | 0.3% | 4 | 4 |
| [`impl EditorNumberShapeCache`](#f0-at-1618) | impl | 1618–1685 | 68 | 0.3% | 4 | 4 |
| [`impl EditorSurface`](#f0-at-1710) | impl | 1710–1802 | 93 | 0.4% | 4 | 4 |
| [`impl WorkspaceWindow`](#f0-at-2349) | impl | 2349–23599 | 21251 | 84.2% | 539 | 539 |
| [`impl Drop for WorkspaceWindow`](#f0-at-23601) | trait impl | 23601–23630 | 30 | 0.1% | 1 | 1 |
| [`impl EntityInputHandler for WorkspaceWindow`](#f0-at-23632) | trait impl | 23632–24147 | 516 | 2.0% | 8 | 8 |
| [`impl Focusable for WorkspaceWindow`](#f0-at-24149) | trait impl | 24149–24153 | 5 | 0.0% | 1 | 1 |
| [`impl Render for EditorSurface`](#f0-at-24161) | trait impl | 24161–24926 | 766 | 3.0% | 1 | 1 |
| [`impl Render for WorkspaceWindow`](#f0-at-24928) | trait impl | 24928–25167 | 240 | 1.0% | 1 | 1 |

<a id="f0-at-782"></a>

#### `impl SettingsSection` — lines 782–821 · 40 lines · 3 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 783–794 | 12 | — | self | 8 | 1 | `title` | — |
| 796–807 | 12 | — | self | 8 | 1 | `preference` | — |
| 809–820 | 12 | — | — | 8 | 1 | `from_preference` | — |

<a id="f0-at-831"></a>

#### `impl FontSettingTarget` — lines 831–840 · 10 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 832–839 | 8 | — | self | 4 | 1 | `title` | — |

<a id="f0-at-955"></a>

#### `impl FileOperationKind` — lines 955–973 · 19 lines · 2 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 956–963 | 8 | — | &self | 1 | 1 | `source` | — |
| 965–972 | 8 | — | &self | 4 | 1 | `progress_message` | — |

<a id="f0-at-1000"></a>

#### `impl EditorTextLayout` — lines 1000–1237 · 238 lines · 9 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1001–1006 | 6 | — | &self | 2 | 1 | `len` | — |
| 1008–1013 | 6 | — | &self | 2 | 1 | `line_height` | — |
| 1015–1022 | 8 | — | &self | 2 | 3 | `bounds` | — |
| 1024–1036 | 13 | — | &self | 2 | 2 | `position_for_index` | — |
| 1038–1059 | 22 | — | &self | 0 | 5 | `starts_a_wrapped_row` | Whether `index` sits exactly on a soft-wrap boundary — that is, whether it is the first byte |
| 1061–1076 | 16 | — | &self | 1 | 1 | `caret_position_for_index` | Caret affinity differs from selection geometry at an exact soft-wrap boundary: GPUI's |
| 1078–1130 | 53 | — | &self | 1 | 3 | `spoken_row_extent` | The **visual row** that `index` starts on, as `(top, width)` in window coordinates: where |
| 1132–1214 | 83 | — | &self | 3 | 4 | `range_row_rects` | The rectangles a byte range covers, one per visual row it spans, in window coordinates. |
| 1216–1236 | 21 | — | &self | 4 | 3 | `index_for_position` | — |

<a id="f0-at-1252"></a>

#### `impl EditorBlockLayout` — lines 1252–1256 · 5 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1253–1255 | 3 | — | &self | 0 | 0 | `block` | — |

<a id="f0-at-1314"></a>

#### `impl PendingEditorBlockLayout` — lines 1314–1324 · 11 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1315–1323 | 9 | — | — | 0 | 0 | `text` | A row that is one run of text: one layout, no cells. Every row except a rendered Markdown |

<a id="f0-at-1443"></a>

#### `impl EditorTableMetricsCache` — lines 1443–1475 · 33 lines · 2 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1444–1456 | 13 | — | &self | 0 | 2 | `get` | — |
| 1458–1474 | 17 | — | &mut self | 1 | 1 | `insert` | — |

<a id="f0-at-1477"></a>

#### `impl EditorPreparedBlockCache` — lines 1477–1547 · 71 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1478–1481 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 1483–1521 | 39 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 1523–1529 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 1531–1546 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f0-at-1549"></a>

#### `impl EditorShapedLineCache` — lines 1549–1616 · 68 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1550–1553 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 1555–1590 | 36 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 1592–1598 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 1600–1615 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f0-at-1618"></a>

#### `impl EditorNumberShapeCache` — lines 1618–1685 · 68 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1619–1622 | 4 | — | &mut self | 0 | 0 | `next_stamp` | — |
| 1624–1659 | 36 | — | &mut self | 2 | 2 | `get_or_insert_with` | — |
| 1661–1667 | 7 | — | &mut self | 1 | 3 | `compact_lru_if_needed` | — |
| 1669–1684 | 16 | — | &mut self | 2 | 3 | `prune` | — |

<a id="f0-at-1710"></a>

#### `impl EditorSurface` — lines 1710–1802 · 93 lines · 4 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 1711–1728 | 18 | — | — | 0 | 1 | `new` | — |
| 1730–1740 | 11 | — | &mut self | 1 | 2 | `projection_generation` | — |
| 1742–1762 | 21 | — | &mut self | 1 | 1 | `typography_generation` | — |
| 1764–1801 | 38 | — | &mut self | 2 | 2 | `editor_text_metrics` | — |

<a id="f0-at-2349"></a>

#### `impl WorkspaceWindow` — lines 2349–23599 · 21251 lines · 539 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 2350–2745 | 396 | pub | — | 16 | 7 | `new` | 1 await |
| 2747–3066 | 320 | — | &mut self | 44 | 4 | `tick` | — |
| 3068–3071 | 4 | — | &mut self | 0 | 0 | `reset_caret_blink` | — |
| 3073–3078 | 6 | — | &mut self | 0 | 0 | `show_notice` | — |
| 3080–3113 | 34 | — | &mut self | 1 | 6 | `confirm_code_copy` | 1 await · Put `COPIED` on the code block that was just copied, and take it off again on its own. |
| 3115–3129 | 15 | — | &mut self | 0 | 0 | `show_find_event` | Put a message on the find bar's own event line for [`FIND_EVENT_TTL`]. |
| 3131–3158 | 28 | — | &mut self | 2 | 6 | `drain_open_requests` | Route file-open requests delivered by the operating system. |
| 3160–3208 | 49 | — | &mut self | 5 | 4 | `spawn_import_external_paths` | Import external paths into the live managed workspace without taking a second vault lock. |
| 3210–3216 | 7 | — | &self | 0 | 1 | `file_id_for_document` | The file a document belongs to, for navigation back to the spoken note. |
| 3218–3249 | 32 | — | &mut self | 1 | 1 | `reveal_spoken_document` | Put the reader in front of the note Read Aloud is speaking. |
| 3251–3260 | 10 | — | &self | 0 | 1 | `vault_display_name` | The vault's folder name, for the media session's album line. |
| 3262–3300 | 39 | — | &mut self | 9 | 4 | `drain_media_session_events` | Apply the transport commands the OS media session delivered since the last frame. |
| 3302–3359 | 58 | — | &self | 4 | 3 | `sync_media_session` | Mirror the read-aloud state into the OS media session. |
| 3361–3369 | 9 | — | &self | 0 | 0 | `active_document_file_name` | Full file name -- extension included -- of the document a plugin transform would run against. |
| 3371–3825 | 455 | — | &mut self | 58 | 7 | `apply_event` | — |
| 3827–3899 | 73 | — | &mut self | 8 | 3 | `apply_reconciled_vault` | — |
| 3901–3917 | 17 | — | &self | 1 | 3 | `request_external_observation` | — |
| 3919–3942 | 24 | — | &self | 0 | 1 | `revalidate_active_document_on_activation` | Re-check the open document against disk when this window regains focus. |
| 3944–3992 | 49 | — | &mut self | 4 | 3 | `reload_document_preserving_view` | — |
| 3994–4028 | 35 | — | &self | 9 | 3 | `revalidate_loaded_documents_from_hints` | — |
| 4030–4123 | 94 | — | &mut self | 13 | 7 | `handle_external_deltas` | — |
| 4125–4336 | 212 | — | &mut self | 33 | 8 | `reindex_vault_deltas` | — |
| 4338–4375 | 38 | — | &self | 2 | 4 | `expected_search_index_files` | — |
| 4377–4605 | 229 | — | &mut self | 20 | 8 | `maybe_reconcile_index_health` | — |
| 4607–4642 | 36 | — | &mut self | 2 | 5 | `ensure_note_loaded` | — |
| 4644–4694 | 51 | — | &mut self | 6 | 2 | `navigate_to_file` | — |
| 4696–4699 | 4 | — | &mut self | 0 | 0 | `spawn_open_note` | — |
| 4701–4713 | 13 | — | &mut self | 0 | 0 | `open_empty_tab` | — |
| 4715–4746 | 32 | — | &mut self | 4 | 2 | `activate_tab_flow` | — |
| 4748–4786 | 39 | — | &mut self | 4 | 2 | `navigate_history` | — |
| 4788–4819 | 32 | — | &mut self | 3 | 2 | `capture_active_view_state` | — |
| 4821–4874 | 54 | — | &mut self | 5 | 1 | `capture_live_view_state_if_changed` | — |
| 4876–4924 | 49 | — | &mut self | 1 | 2 | `restore_active_view_state` | — |
| 4926–4956 | 31 | — | &mut self | 5 | 2 | `on_tree_click` | — |
| 4958–4971 | 14 | — | &mut self | 2 | 1 | `toggle_tree_folder` | — |
| 4973–4988 | 16 | — | &mut self | 3 | 2 | `on_tree_double_click` | — |
| 4990–5021 | 32 | — | &mut self | 3 | 3 | `toggle_task_checkbox_at` | — |
| 5023–5062 | 40 | — | &mut self | 6 | 5 | `begin_editor_selection` | — |
| 5064–5101 | 38 | — | &mut self | 6 | 3 | `begin_editor_click_selection` | — |
| 5103–5125 | 23 | — | &mut self | 3 | 1 | `extend_editor_selection` | — |
| 5127–5130 | 4 | — | &mut self | 0 | 0 | `end_editor_selection` | — |
| 5132–5141 | 10 | — | &self | 0 | 0 | `editor_drag_autoscroll_velocity` | Signed pixels per autoscroll tick for a pointer at `pointer_y`, or `None` while the pointer |
| 5143–5182 | 40 | — | &mut self | 3 | 5 | `update_editor_drag_autoscroll` | 1 await · Start, retarget or stop the edge-autoscroll that belongs to the current drag-selection. |
| 5184–5218 | 35 | — | &mut self | 3 | 1 | `tick_editor_drag_autoscroll` | One autoscroll tick. Returns whether the task should keep running. |
| 5220–5222 | 3 | — | &mut self | 0 | 0 | `stop_editor_drag_autoscroll` | — |
| 5224–5243 | 20 | — | &mut self | 0 | 2 | `extend_editor_selection_to_pointer` | Extend the drag-selection to the row under `pointer`, falling back to the closest painted row |
| 5245–5556 | 312 | — | &mut self | 53 | 5 | `on_key_down` | — |
| 5558–5576 | 19 | — | &self | 0 | 0 | `editor_accepts_platform_input` | — |
| 5578–5585 | 8 | — | &mut self | 1 | 1 | `finish_ime_composition` | — |
| 5587–5603 | 17 | — | &mut self | 2 | 1 | `rebase_spellcheck_cache_after_edit` | — |
| 5605–5629 | 25 | — | &mut self | 0 | 0 | `platform_edit_applied` | — |
| 5631–5648 | 18 | — | &mut self | 1 | 1 | `capture_edit_scroll_anchor` | Remember the content the viewport's top edge is over, so the next frame can put it back. |
| 5650–5667 | 18 | — | &mut self | 1 | 1 | `sync_reveal_to_active_cursor` | — |
| 5669–5689 | 21 | — | &mut self | 0 | 1 | `queue_active_caret_reveal_after_layout` | — |
| 5691–5698 | 8 | — | &mut self | 0 | 0 | `cancel_pending_caret_reveal` | — |
| 5700–5739 | 40 | — | &self | 1 | 1 | `active_caret_is_far_offscreen` | — |
| 5741–5785 | 45 | — | &mut self | 4 | 7 | `animate_far_offscreen_enter_to_caret` | 1 await |
| 5787–5797 | 11 | — | &mut self | 0 | 0 | `ensure_active_caret_visible` | Keep keyboard-driven caret navigation inside the editor viewport. The paint-ready |
| 5799–5807 | 9 | — | &mut self | 0 | 0 | `ensure_active_caret_visible_after_edit` | Deferred finish for an edit-driven reveal. |
| 5809–5910 | 102 | — | &mut self | 10 | 7 | `reveal_active_caret` | — |
| 5912–5985 | 74 | — | &mut self | 4 | 4 | `move_vertical_caret_visual` | Move the caret by one *shaped visual row*, rather than one source line. The cache is |
| 5987–6003 | 17 | — | &mut self | 2 | 3 | `begin_rename_selected` | — |
| 6005–6044 | 40 | — | &mut self | 3 | 2 | `begin_rename_on` | — |
| 6046–6168 | 123 | — | &mut self | 29 | 5 | `handle_rename_key` | — |
| 6170–6179 | 10 | — | &self | 0 | 1 | `copy_rename_selection` | — |
| 6181–6191 | 11 | — | &mut self | 0 | 3 | `cut_rename_selection` | — |
| 6193–6203 | 11 | — | &mut self | 0 | 1 | `paste_rename_clipboard` | — |
| 6205–6212 | 8 | — | &mut self | 0 | 1 | `select_all_rename` | — |
| 6214–6250 | 37 | — | &self | 6 | 7 | `default_rename_stem` | — |
| 6252–6282 | 31 | — | &mut self | 2 | 1 | `focus_editor_body_start` | Put the caret at the start of the note body and bring the viewport with it. |
| 6284–6378 | 95 | — | &mut self | 10 | 2 | `commit_rename` | — |
| 6380–6453 | 74 | — | &mut self | 6 | 5 | `begin_file_operation` | — |
| 6455–6469 | 15 | — | &mut self | 2 | 2 | `advance_pending_file_operation` | — |
| 6471–6481 | 11 | — | &mut self | 1 | 1 | `cancel_pending_file_operation_for` | — |
| 6483–6502 | 20 | — | &mut self | 0 | 1 | `arm_pending_rename_preview` | Arm the optimistic name a rename shows until its reconcile lands. |
| 6504–6617 | 114 | — | &mut self | 14 | 6 | `spawn_file_operation` | — |
| 6619–6632 | 14 | — | &mut self | 1 | 5 | `begin_move` | 1 await |
| 6634–6672 | 39 | — | &mut self | 3 | 3 | `finish_move_destination` | — |
| 6674–6695 | 22 | — | &mut self | 0 | 1 | `begin_trash` | — |
| 6697–6712 | 16 | — | &mut self | 1 | 2 | `reveal_in_file_manager` | — |
| 6714–6723 | 10 | — | &mut self | 0 | 0 | `on_rename_selected` | — |
| 6725–6736 | 12 | — | &mut self | 3 | 1 | `handle_search_key` | — |
| 6738–6808 | 71 | — | &mut self | 14 | 2 | `handle_global_search_key` | — |
| 6810–6812 | 3 | — | &self | 0 | 0 | `vault_switcher_accepts_platform_input` | — |
| 6814–6820 | 7 | — | &self | 1 | 1 | `normalized_vault_switcher_utf16_range` | — |
| 6822–6834 | 13 | — | &self | 1 | 2 | `vault_switcher_caret_utf16` | — |
| 6836–6843 | 8 | — | &mut self | 0 | 0 | `set_vault_switcher_selection` | — |
| 6845–6892 | 48 | — | &mut self | 4 | 2 | `replace_vault_switcher_text` | — |
| 6894–6988 | 95 | — | &mut self | 16 | 9 | `handle_vault_switcher_key` | — |
| 6990–6992 | 3 | — | &self | 0 | 0 | `search_accepts_platform_input` | — |
| 6994–7003 | 10 | — | &self | 0 | 0 | `search_captures_keyboard` | Whether the search surface currently owns the keyboard. |
| 7005–7011 | 7 | — | &self | 1 | 1 | `normalized_search_input_utf16_range` | — |
| 7013–7025 | 13 | — | &self | 1 | 2 | `search_input_caret_utf16` | — |
| 7027–7034 | 8 | — | &mut self | 0 | 0 | `set_search_input_selection` | — |
| 7036–7059 | 24 | — | &self | 2 | 2 | `search_input_utf16_for_point` | — |
| 7061–7102 | 42 | — | &mut self | 4 | 6 | `begin_search_input_pointer` | — |
| 7104–7111 | 8 | — | &self | 0 | 0 | `search_input_word_utf16` | The UTF-16 range of the word under `caret_utf16` in the sidebar search field. |
| 7113–7133 | 21 | — | &mut self | 2 | 1 | `update_search_input_drag` | Extend the sidebar search selection while the left button is held. |
| 7135–7137 | 3 | — | &mut self | 0 | 0 | `end_search_input_drag` | — |
| 7151–7157 | 7 | — | &self | 2 | 1 | `filter_field` | The field `target` names. |
| 7159–7164 | 6 | — | &mut self | 2 | 1 | `filter_field_mut` | — |
| 7166–7175 | 10 | — | &self | 0 | 1 | `active_filter_target` | Which filter owns the keyboard, if either. |
| 7177–7179 | 3 | — | &self | 0 | 0 | `filter_accepts_platform_input` | — |
| 7181–7191 | 11 | — | &self | 0 | 0 | `sidebar_filter_folded` | The sidebar filter's query in the one form both sidebar views compare against: trimmed and |
| 7193–7196 | 4 | — | &self | 0 | 0 | `filter_bounds_for` | Where `target`'s text was painted, for point-to-offset mapping. |
| 7198–7232 | 35 | — | &self | 2 | 2 | `filter_utf16_for_point` | The UTF-16 offset under `point` in `target`'s field, by walking the query at the size it was |
| 7234–7249 | 16 | — | &mut self | 1 | 1 | `focus_filter` | Give one filter the keyboard and take it away from every other text surface. |
| 7251–7260 | 10 | — | &mut self | 1 | 1 | `release_filter_fields` | Take the keyboard away from both filter fields. |
| 7262–7303 | 42 | — | &mut self | 4 | 6 | `begin_filter_pointer` | — |
| 7305–7327 | 23 | — | &mut self | 2 | 1 | `update_filter_drag` | Extend `target`'s selection while the left button is held. |
| 7329–7331 | 3 | — | &mut self | 0 | 0 | `end_filter_drag` | — |
| 7333–7335 | 3 | — | &mut self | 0 | 0 | `move_filter_caret` | — |
| 7337–7340 | 4 | — | &mut self | 0 | 0 | `move_filter_caret_to_edge` | — |
| 7342–7354 | 13 | — | &mut self | 0 | 0 | `replace_filter_text` | — |
| 7356–7362 | 7 | — | &mut self | 1 | 1 | `delete_filter_text` | — |
| 7364–7371 | 8 | — | &mut self | 1 | 1 | `clear_filter` | The cross on the right of a field: empty it, keep the keyboard. |
| 7373–7422 | 50 | — | &mut self | 10 | 2 | `handle_filter_key` | — |
| 7424–7430 | 7 | — | &self | 0 | 1 | `copy_filter_selection` | — |
| 7432–7439 | 8 | — | &mut self | 0 | 1 | `cut_filter_selection` | — |
| 7441–7449 | 9 | — | &mut self | 1 | 1 | `paste_filter_clipboard` | — |
| 7451–7454 | 4 | — | &mut self | 0 | 0 | `select_all_filter` | — |
| 7456–7473 | 18 | — | &self | 1 | 3 | `search_input_adjacent_caret_utf16` | — |
| 7475–7499 | 25 | — | &mut self | 5 | 3 | `move_search_input_caret` | — |
| 7501–7516 | 16 | — | &mut self | 3 | 2 | `move_search_input_caret_to_edge` | — |
| 7518–7534 | 17 | — | &mut self | 3 | 2 | `search_query_mutated` | — |
| 7536–7546 | 11 | — | &mut self | 2 | 2 | `apply_search_input_history` | — |
| 7548–7599 | 52 | — | &mut self | 5 | 3 | `replace_search_input_text` | — |
| 7601–7619 | 19 | — | &mut self | 2 | 3 | `delete_search_input_text` | — |
| 7621–7731 | 111 | — | &mut self | 22 | 4 | `handle_spotlight_key` | — |
| 7733–7739 | 7 | — | &self | 3 | 1 | `current_search_len` | — |
| 7741–7760 | 20 | — | &mut self | 2 | 1 | `move_global_search_selection` | Move the sidebar search selection by `delta`, loading the page it lands on. |
| 7762–7781 | 20 | — | &mut self | 0 | 0 | `close_spotlight` | — |
| 7783–7793 | 11 | — | &mut self | 0 | 0 | `invalidate_search_dispatch` | — |
| 7795–7808 | 14 | — | &mut self | 3 | 2 | `search_as_typed` | — |
| 7810–7824 | 15 | — | &mut self | 3 | 2 | `accept_search_suggestion` | — |
| 7826–7842 | 17 | — | &mut self | 3 | 2 | `search_options_changed` | — |
| 7844–7849 | 6 | — | &mut self | 0 | 0 | `toggle_loose_search` | — |
| 7851–7854 | 4 | — | &mut self | 0 | 0 | `toggle_regex_search` | — |
| 7856–7859 | 4 | — | &mut self | 0 | 0 | `toggle_search_case` | — |
| 7861–7864 | 4 | — | &mut self | 0 | 0 | `toggle_search_whole_word` | — |
| 7866–7875 | 10 | — | &self | 0 | 0 | `is_temporary_workspace` | Whether this window's workspace is InkVault's managed Temporary-files workspace. |
| 7877–7913 | 37 | — | &self | 0 | 4 | `external_entry_statuses` | The managed external entries as `path -> (effective status, virtual display name)`. |
| 7915–7948 | 34 | — | &mut self | 4 | 2 | `reobserve_external_existence_if_stale` | Re-check that the mirrors and their external sources still exist, at most once per `floor`. |
| 7950–7956 | 7 | — | &self | 0 | 1 | `external_display_name_for_path` | — |
| 7958–7962 | 5 | — | &self | 0 | 0 | `display_name_for_path` | — |
| 7964–7975 | 12 | — | &self | 0 | 3 | `document_language_for_path` | — |
| 7977–7982 | 6 | — | &self | 0 | 1 | `display_name_for_search_path` | — |
| 7984–7994 | 11 | — | &self | 1 | 2 | `display_path_item_detail` | — |
| 7996–8031 | 36 | — | &mut self | 3 | 3 | `refresh_external_quick_open_items` | — |
| 8033–8183 | 151 | — | &mut self | 12 | 5 | `refresh_spotlight_fast` | — |
| 8185–8227 | 43 | — | &mut self | 5 | 2 | `refresh_global_search_fast` | — |
| 8229–8237 | 9 | — | &mut self | 0 | 0 | `enter_spotlight_scope` | — |
| 8239–8267 | 29 | — | &mut self | 0 | 1 | `enter_current_file_spotlight_scope` | — |
| 8269–8278 | 10 | — | &mut self | 0 | 0 | `leave_spotlight_scope` | — |
| 8280–8318 | 39 | — | &mut self | 11 | 2 | `execute_spotlight_command` | — |
| 8320–8432 | 113 | — | &mut self | 14 | 5 | `activate_search_selection` | — |
| 8434–8483 | 50 | — | &mut self | 3 | 3 | `apply_pending_search_jump` | — |
| 8485–8614 | 130 | — | &mut self | 15 | 5 | `maybe_dispatch_search` | — |
| 8616–8754 | 139 | — | &mut self | 16 | 9 | `apply_search_result` | — |
| 8756–8801 | 46 | — | &mut self | 3 | 2 | `maybe_dispatch_search_highlights` | — |
| 8803–8830 | 28 | — | &mut self | 2 | 1 | `apply_search_highlight_result` | — |
| 8832–8840 | 9 | — | &mut self | 0 | 0 | `clear_spellcheck_pass` | Forget the last spell-check pass: its misspelled ranges and the corrections it warmed. |
| 8842–8902 | 61 | — | &mut self | 5 | 2 | `maybe_dispatch_spellcheck` | — |
| 8904–8945 | 42 | — | &mut self | 5 | 2 | `apply_spellcheck_result` | — |
| 8947–8961 | 15 | — | &self | 0 | 0 | `active_caret_popup_anchor` | — |
| 8963–9003 | 41 | — | &self | 3 | 2 | `spell_suggestion_request_at` | Build a suggestion request for the misspelled range containing `offset`. |
| 9005–9037 | 33 | — | &mut self | 1 | 1 | `request_spell_suggestions` | — |
| 9039–9046 | 8 | — | &mut self | 0 | 0 | `apply_spell_suggestion_result` | Route one worker answer to the surface that asked for it. |
| 9048–9102 | 55 | — | &mut self | 5 | 3 | `apply_spell_popup_result` | Deliver a suggestion answer to the caret-anchored `Alt+Enter` popup. |
| 9104–9122 | 19 | — | &mut self | 0 | 1 | `apply_selected_spell_suggestion` | — |
| 9124–9163 | 40 | — | &mut self | 4 | 1 | `replace_spelling` | Replace `word` at `source_range` with `replacement`, refusing a stale target. |
| 9165–9198 | 34 | — | &mut self | 7 | 3 | `handle_spell_suggestion_key` | — |
| 9200–9209 | 10 | — | &mut self | 0 | 0 | `clear_search_highlights` | — |
| 9211–9220 | 10 | — | &mut self | 0 | 0 | `open_find_in_file` | — |
| 9222–9233 | 12 | — | &mut self | 0 | 0 | `open_find_replace` | `Cmd+Alt+F`: open the bar with the replace row expanded. |
| 9235–9241 | 7 | — | &mut self | 1 | 1 | `toggle_find_replace_row` | — |
| 9243–9253 | 11 | — | &mut self | 1 | 1 | `close_find_in_file` | — |
| 9255–9268 | 14 | — | &mut self | 0 | 0 | `find_query_mutated` | A query edit invalidates the match set. A replacement edit does not: the replacement text |
| 9270–9325 | 56 | — | &mut self | 14 | 4 | `handle_find_key` | — |
| 9327–9357 | 31 | — | &mut self | 1 | 1 | `replace_active_find_match` | Replace the active match with the replacement text, as one undoable step. |
| 9359–9416 | 58 | — | &mut self | 5 | 2 | `replace_active_find_match_and_navigate` | Replace the active match and step to the neighbouring one. |
| 9418–9423 | 6 | — | &self | 0 | 0 | `caret_offset_after_edit` | The active document's caret offset, for anchoring a reveal on the text an edit just wrote. |
| 9425–9447 | 23 | — | &mut self | 2 | 1 | `replace_all_find_matches` | Replace every match in the current match set, as one undoable step. |
| 9449–9472 | 24 | — | &self | 0 | 1 | `find_replacement_edits` | The edits that applying the replacement template to `ranges` would produce. |
| 9474–9576 | 103 | — | &mut self | 11 | 3 | `apply_find_replacement` | Apply the replacement template to `ranges` as one transaction on the active document, |
| 9578–9582 | 5 | — | &self | 0 | 0 | `find_accepts_platform_input` | Whether a keystroke or a paste in this bar belongs to the find fields rather than the note. |
| 9584–9604 | 21 | — | &self | 0 | 0 | `find_match_set_is_live_for` | Whether the find bar's match set is still a statement about the note on screen. |
| 9606–9616 | 11 | — | &self | 0 | 1 | `find_match_set_is_live` | [`Self::find_match_set_is_live_for`] against the live document and revision. |
| 9618–9631 | 14 | — | &self | 1 | 2 | `live_find_matches` | The find bar's match set, but only while it is still a statement about the note on screen. |
| 9633–9647 | 15 | — | &mut self | 1 | 1 | `paste_find_clipboard` | Paste into whichever find field has focus. |
| 9649–9656 | 8 | — | &mut self | 0 | 1 | `copy_find_selection` | Copy the focused find field's selection, if any. |
| 9658–9670 | 13 | — | &mut self | 1 | 1 | `cut_find_selection` | Cut the focused find field's selection, if any. |
| 9672–9679 | 8 | — | &mut self | 1 | 1 | `select_all_find` | `Cmd+A` inside the find bar selects the focused field's text, never the note's. |
| 9681–9688 | 8 | — | &mut self | 1 | 1 | `insert_find_text` | Insert `text` at the focused find field's caret. |
| 9690–9713 | 24 | — | &mut self | 3 | 2 | `replace_find_text` | Platform text replacement (typing, paste, IME) into the focused find field. |
| 9715–9728 | 14 | — | &mut self | 1 | 1 | `set_find_options` | — |
| 9730–9763 | 34 | — | &mut self | 3 | 2 | `maybe_dispatch_find` | — |
| 9765–9827 | 63 | — | &mut self | 7 | 3 | `apply_find_result` | — |
| 9829–9851 | 23 | — | &self | 2 | 2 | `resolve_find_reveal_anchor` | Resolve a [`FindRevealAnchor`] against the match set that just arrived. |
| 9853–9866 | 14 | — | &mut self | 0 | 0 | `clear_find_results` | — |
| 9868–9918 | 51 | — | &mut self | 6 | 3 | `navigate_find_match` | Step the active match one position and show it. |
| 9920–9937 | 18 | — | &mut self | 1 | 1 | `reveal_find_match` | The `Find` control: show the match the counter already names. |
| 9939–9943 | 5 | — | &mut self | 0 | 0 | `toggle_find_bar_width` | Toggle the bar between its standard width and the full width of the editor. |
| 9945–9984 | 40 | — | &mut self | 1 | 1 | `scroll_to_active_find_match` | Bring the active match into view, and leave the viewport alone when it is already there. |
| 9986–10011 | 26 | — | &mut self | 1 | 1 | `reveal_editor_source_offset` | Bring `offset` into view, centred, unless the row it sits on is already on screen. |
| 10013–10034 | 22 | — | &self | 0 | 1 | `editor_source_line_is_on_screen` | Whether the block holding `source_line` is inside the editor viewport, whole. |
| 10036–10090 | 55 | — | &mut self | 6 | 4 | `open_link_at` | Activate the link under `offset`, returning whether there was a link there at all. |
| 10092–10105 | 14 | — | &mut self | 1 | 1 | `on_open_link` | — |
| 10107–10109 | 3 | — | &mut self | 0 | 0 | `on_find_in_file` | — |
| 10111–10124 | 14 | — | &mut self | 1 | 2 | `on_toggle_find_replace` | — |
| 10126–10128 | 3 | — | &mut self | 0 | 0 | `on_open_settings` | — |
| 10130–10137 | 8 | — | &mut self | 0 | 0 | `on_open_vault_manager` | — |
| 10139–10143 | 5 | — | &mut self | 1 | 1 | `on_zoom_in` | — |
| 10145–10149 | 5 | — | &mut self | 1 | 1 | `on_zoom_out` | — |
| 10151–10155 | 5 | — | &mut self | 1 | 1 | `on_zoom_reset` | — |
| 10157–10187 | 31 | — | &self | 0 | 0 | `zoom_shortcut_targets_editor` | Whether `Cmd`+`=` / `-` / `0` is meant for the note text rather than the application shell. |
| 10189–10197 | 9 | — | &mut self | 0 | 0 | `step_editor_font_size` | Resize the note text by `delta` points. |
| 10199–10214 | 16 | — | &mut self | 1 | 1 | `set_editor_font_size` | — |
| 10216–10235 | 20 | — | &mut self | 1 | 2 | `toggle_reading_mode` | — |
| 10237–10253 | 17 | — | &mut self | 1 | 2 | `toggle_show_markdown_source` | — |
| 10255–10276 | 22 | — | &mut self | 1 | 2 | `toggle_read_only_mode` | Turn the global read-only lock on or off. |
| 10278–10291 | 14 | — | &mut self | 1 | 2 | `toggle_editor_width_mode` | — |
| 10293–10304 | 12 | — | &self | 0 | 0 | `editor_is_read_only` | Whether the editor refuses every change right now. |
| 10306–10318 | 13 | — | — | 0 | 1 | `keystroke_attempts_edit` | — |
| 10320–10336 | 17 | — | &mut self | 2 | 3 | `show_read_only_edit_notice` | The alert shown when a change is refused because the editor is locked. |
| 10338–10346 | 9 | — | &mut self | 0 | 0 | `reset_minimap_for_navigation` | — |
| 10348–10370 | 23 | — | &mut self | 2 | 2 | `apply_minimap_result` | — |
| 10372–10451 | 80 | — | &mut self | 9 | 3 | `maybe_dispatch_minimap` | — |
| 10453–10459 | 7 | — | &self | 0 | 0 | `minimap_effective_max_columns` | — |
| 10461–10482 | 22 | — | &self | 4 | 4 | `minimap_should_reserve` | — |
| 10484–10562 | 79 | — | &self | 2 | 1 | `minimap_viewport_rows` | The minimap band's rows: `(the row the viewport starts at, how many rows the viewport shows)`. |
| 10564–10576 | 13 | — | &self | 0 | 2 | `minimap_scroll_progress` | The editor scrollbar's own progress -- `0.0` at the top of the note, `1.0` at its bottom. |
| 10578–10589 | 12 | — | &self | 0 | 0 | `minimap_bottom_padding_units` | The editor's own bottom padding, in editor body rows. |
| 10591–10609 | 19 | — | &mut self | 1 | 1 | `scroll_editor_to_source_line` | — |
| 10611–10632 | 22 | — | &mut self | 1 | 1 | `scroll_editor_to_list_offset` | Put `offset` at the top of the viewport, exactly — block and pixel offset into that block. |
| 10634–10662 | 29 | — | &mut self | 0 | 0 | `scroll_editor_to_source_line_centred` | Scroll so the hit lands in the middle of the viewport rather than at its top edge. |
| 10664–10689 | 26 | — | &self | 1 | 1 | `centred_scroll_row_offset` | How much the centred pull-up has to be shortened so the hit's own **row** lands in the middle. |
| 10691–10705 | 15 | — | &self | 1 | 1 | `centre_editor_list_on_top` | Pull the viewport up by half its own height, so the row at its top edge lands in the middle. |
| 10707–10749 | 43 | — | &self | 1 | 1 | `editor_row_offset_in_block` | How far the visual row holding `offset` sits below the top of the block it is in, in pixels. |
| 10751–10772 | 22 | — | &self | 1 | 1 | `editor_block_for_offset` | The block that presents the source byte `offset`, and the source line the list addresses it |
| 10774–10779 | 6 | — | &mut self | 0 | 0 | `sync_editor_top_anchor` | Re-read the viewport's top row after a scroll moved it behind the anchor's back. |
| 10781–10792 | 12 | — | &mut self | 0 | 0 | `cancel_editor_scroll_tween` | Drop any in-flight editor scroll animation. |
| 10794–10805 | 12 | — | &mut self | 0 | 0 | `request_animated_editor_scroll` | Queue an animated move of the editor viewport to `target_source_line`. |
| 10807–10834 | 28 | — | &mut self | 1 | 1 | `request_animated_editor_scroll_to_offset` | Queue an animated move that lands `target` at the top of the viewport, exactly. |
| 10836–10844 | 9 | — | &mut self | 0 | 0 | `request_animated_editor_scroll_centred` | Queue an animated move that lands `target_source_line` in the middle of the viewport, with |
| 10846–10863 | 18 | — | &mut self | 1 | 1 | `request_editor_scroll_tween` | — |
| 10865–10943 | 79 | — | &mut self | 8 | 8 | `start_pending_editor_scroll_tween` | 1 await · Start the tween queued by [`Self::request_animated_editor_scroll`], if there is one. |
| 10945–10971 | 27 | — | &mut self | 2 | 2 | `scroll_editor_from_minimap_wheel` | — |
| 10973–11039 | 67 | — | &mut self | 2 | 1 | `page_editor_viewport` | Move the editor by one page — the step a reader expects from `PageUp`/`PageDown`. |
| 11041–11057 | 17 | — | &self | 0 | 1 | `editor_page_row_height` | The height of one line of body text, in pixels. |
| 11059–11076 | 18 | — | &self | 0 | 0 | `editor_page_metric_row_height` | The settings-derived estimate of one line's height, in pixels. |
| 11078–11099 | 22 | — | &self | 3 | 2 | `editor_measured_row_height` | The most common height among the item boxes the previous frame painted, in pixels. |
| 11101–11104 | 4 | — | &self | 0 | 0 | `editor_page_overlap_px` | How much of the previous screen a page turn keeps on screen, in pixels. |
| 11106–11114 | 9 | — | &self | 0 | 0 | `editor_page_step_px` | One page, in pixels: the distance the viewport top travels on a page turn. |
| 11116–11146 | 31 | — | &self | 1 | 1 | `editor_page_path` | The straight pixel line this turn travels, or `None` when it has no measured travel to make. |
| 11148–11159 | 12 | — | &self | 0 | 2 | `editor_pointer_rows_are_current` | Whether `editor_pointer_rows` describes the screen the reader is looking at. |
| 11161–11197 | 37 | — | &self | 4 | 3 | `editor_page_target` | The position one page away in `direction` (`> 0` is down), or `None` when there is no move. |
| 11199–11225 | 27 | — | &self | 1 | 1 | `editor_page_down_target` | The page down target: one screen on from the reader, as a content distance. |
| 11227–11264 | 38 | — | &self | 2 | 2 | `editor_page_metric_target` | A page step in the line metric, for when there is no measured frame to step from. |
| 11266–11282 | 17 | — | &self | 1 | 3 | `editor_page_base_line` | The source line the viewport top is on, for a step that has no measured frame to read. |
| 11284–11293 | 10 | — | &self | 0 | 2 | `editor_page_anchor_is_current` | Whether the last remembered page position is where the reader is. |
| 11295–11311 | 17 | — | &self | 1 | 1 | `editor_page_remembered_target` | The remembered position one page up, if the history still describes where the reader is. |
| 11313–11358 | 46 | — | &mut self | 6 | 3 | `record_editor_page_target` | Record where a page turn is taking the reader, so the way back is a position and not a guess. |
| 11360–11370 | 11 | — | &self | 0 | 1 | `editor_page_history_is_stale` | Whether the page history was built against geometry that no longer exists. |
| 11372–11389 | 18 | — | &mut self | 2 | 1 | `settle_editor_page_history` | Settle the page history once the turn in flight has landed. |
| 11391–11413 | 23 | — | &self | 2 | 1 | `editor_page_controls_enabled` | Which of the page controls can still move the viewport — the pair's enabled state. |
| 11415–11423 | 9 | — | &self | 0 | 0 | `minimap_band_scale` | The band's share of the panel, `H_slider / H_view`, from the one geometry the painter uses. |
| 11425–11438 | 14 | — | &self | 0 | 0 | `scrollbar_track_progress` | The scroll progress a press at `click_fraction` of a scrollbar-height column asks for. |
| 11440–11454 | 15 | — | &self | 0 | 0 | `minimap_band_geometry` | `(panel rows, the scrollbar's progress, band rows, map offset rows)` -- the one geometry. |
| 11456–11460 | 5 | — | &self | 0 | 1 | `minimap_total_rows` | — |
| 11462–11466 | 5 | — | &self | 0 | 1 | `minimap_pointer_ratio` | — |
| 11468–11522 | 55 | — | &mut self | 3 | 4 | `begin_minimap_gesture` | — |
| 11524–11568 | 45 | — | &mut self | 4 | 1 | `update_minimap_drag` | — |
| 11570–11584 | 15 | — | &mut self | 1 | 1 | `finish_minimap_gesture` | — |
| 11586–11595 | 10 | — | &self | 0 | 3 | `editor_is_historical_preview` | — |
| 11597–11624 | 28 | — | &self | 1 | 2 | `live_position_for_historical_offset` | — |
| 11626–11639 | 14 | — | &self | 2 | 2 | `current_editor_top_source_line` | — |
| 11641–11662 | 22 | — | &mut self | 2 | 2 | `maybe_autosave` | — |
| 11664–11713 | 50 | — | &mut self | 2 | 2 | `queue_save` | — |
| 11715–11993 | 279 | — | &mut self | 31 | 8 | `apply_save_result` | — |
| 11995–12086 | 92 | — | &mut self | 9 | 4 | `request_vault_switch` | — |
| 12088–12102 | 15 | — | &mut self | 2 | 2 | `advance_pending_vault_switch` | — |
| 12104–12114 | 11 | — | &mut self | 1 | 1 | `cancel_pending_vault_switch_for` | — |
| 12116–12190 | 75 | — | &mut self | 4 | 7 | `spawn_workspace_switch` | 1 await |
| 12192–12205 | 14 | — | &mut self | 1 | 5 | `begin_open_vault` | 1 await |
| 12207–12209 | 3 | — | &mut self | 0 | 0 | `on_open_vault` | — |
| 12211–12231 | 21 | — | &mut self | 3 | 2 | `ensure_manual_tree_order_seeded` | — |
| 12233–12253 | 21 | — | &mut self | 3 | 2 | `ensure_manual_flat_file_order_seeded` | — |
| 12255–12293 | 39 | — | &mut self | 6 | 2 | `rewrite_vault_metadata_path_prefix` | — |
| 12295–12324 | 30 | — | &mut self | 3 | 2 | `remove_vault_metadata_path_prefix` | — |
| 12326–12378 | 53 | — | &mut self | 1 | 5 | `place_manual_tree_path_after` | — |
| 12380–12414 | 35 | — | &mut self | 2 | 3 | `place_manual_flat_file_path_after` | — |
| 12416–12442 | 27 | — | &mut self | 4 | 4 | `reconcile_manual_created_paths` | — |
| 12444–12456 | 13 | — | &mut self | 0 | 0 | `begin_tree_drag_candidate` | — |
| 12458–12474 | 17 | — | &mut self | 3 | 1 | `update_tree_drag` | — |
| 12476–12576 | 101 | — | &mut self | 12 | 4 | `finish_tree_drag` | — |
| 12578–12586 | 9 | — | &mut self | 2 | 1 | `persist_vault_metadata` | — |
| 12588–12614 | 27 | — | &mut self | 0 | 3 | `persist_vault_presentation` | — |
| 12616–12626 | 11 | — | &mut self | 1 | 1 | `persist_app_settings` | — |
| 12628–12636 | 9 | — | &mut self | 1 | 1 | `set_sidebar_visible` | — |
| 12638–12653 | 16 | — | &mut self | 1 | 1 | `show_file_tree` | — |
| 12655–12661 | 7 | — | &mut self | 0 | 0 | `show_flat_files` | — |
| 12663–12687 | 25 | — | &mut self | 3 | 2 | `enter_sidebar_file_view` | What showing a file panel means for the list's scroll: follow centres, otherwise the reader's |
| 12689–12721 | 33 | — | &mut self | 4 | 3 | `set_sidebar_sort` | — |
| 12723–12725 | 3 | — | &mut self | 0 | 0 | `toggle_sidebar` | — |
| 12727–12734 | 8 | — | &mut self | 0 | 0 | `on_toggle_editor_focus` | — |
| 12736–12738 | 3 | — | &mut self | 0 | 0 | `on_toggle_sidebar` | — |
| 12740–12756 | 17 | — | &mut self | 1 | 1 | `toggle_vault_switcher` | — |
| 12758–12767 | 10 | — | &mut self | 1 | 1 | `close_vault_switcher` | — |
| 12769–12776 | 8 | — | &mut self | 0 | 0 | `open_known_vault` | — |
| 12778–12791 | 14 | — | &mut self | 0 | 4 | `open_vault_manager` | — |
| 12793–12818 | 26 | — | &mut self | 1 | 4 | `open_settings` | — |
| 12820–12826 | 7 | — | &mut self | 1 | 1 | `close_settings` | — |
| 12828–12831 | 4 | — | &mut self | 0 | 0 | `begin_sidebar_resize` | — |
| 12833–12843 | 11 | — | &self | 0 | 0 | `sidebar_resize_owns_cursor` | True while the sidebar resize affordance owns the pointer cursor: the pointer is inside the |
| 12845–12857 | 13 | — | &mut self | 2 | 1 | `update_sidebar_resize` | — |
| 12859–12866 | 8 | — | &mut self | 1 | 1 | `end_sidebar_resize` | — |
| 12868–12877 | 10 | — | &self | 0 | 0 | `right_pane_visible` | Whether the right pane is showing. |
| 12879–12881 | 3 | — | &mut self | 0 | 0 | `toggle_right_pane` | — |
| 12883–12901 | 19 | — | &mut self | 2 | 2 | `set_right_pane_visible` | — |
| 12903–12910 | 8 | — | &mut self | 0 | 0 | `request_outline_center` | Ask the outline to bring the caret's heading into the middle of the pane. |
| 12912–12926 | 15 | — | &mut self | 1 | 1 | `set_right_pane_mode` | Switch the pane's mode. |
| 12928–12936 | 9 | — | &mut self | 0 | 0 | `begin_right_pane_resize` | — |
| 12938–12942 | 5 | — | &self | 0 | 0 | `right_pane_resize_owns_cursor` | See `sidebar_resize_owns_cursor` — the pane's band straddles the seam, so half of it lies over |
| 12944–12958 | 15 | — | &mut self | 2 | 1 | `update_right_pane_resize` | — |
| 12960–12968 | 9 | — | &mut self | 1 | 1 | `end_right_pane_resize` | — |
| 12970–12980 | 11 | — | &self | 0 | 0 | `editor_scrollbar_row_height` | The row height the editor's scrollbar geometry is expressed in. |
| 12982–12994 | 13 | — | &self | 0 | 0 | `editor_block_line_height` | One source line of `block_index` as that block **really paints it**, in pixels. |
| 12996–13007 | 12 | — | &self | 0 | 1 | `editor_block_line_metric` | The line height the scrollbar's two directions must agree on for `block_index`: the block's |
| 13009–13018 | 10 | — | &self | 0 | 1 | `editor_scroll_owned_by_hand` | Whether a hand is dragging the editor's scroll right now — the editor's own thumb, or the |
| 13020–13027 | 8 | — | &self | 1 | 2 | `editor_position_authority` | Which source should name the editor viewport's top in this frame's scrollbar geometry. |
| 13029–13091 | 63 | — | &self | 3 | 4 | `editor_scrollbar_units` | — |
| 13093–13172 | 80 | — | &self | 8 | 3 | `editor_scrollbar_observed_units` | — |
| 13174–13256 | 83 | — | &self | 3 | 3 | `editor_scrollbar_target_offset` | — |
| 13258–13403 | 146 | — | &self | 14 | 4 | `scrollbar_metrics` | Returns `(origin_y, viewport_height, visible_fraction, progress)`. |
| 13405–13427 | 23 | — | &mut self | 0 | 1 | `begin_scrollbar_drag` | — |
| 13429–13459 | 31 | — | &mut self | 1 | 2 | `jump_scrollbar_from_pointer` | A press on the empty scrollbar track goes to the clicked position, animated through the |
| 13461–13490 | 30 | — | &mut self | 4 | 2 | `arm_scrollbar_drag` | Record that the pointer now owns the thumb, and tell the surface it is being dragged. |
| 13492–13566 | 75 | — | &mut self | 7 | 3 | `apply_scrollbar_progress` | Move the surface `kind` scrolls to `target_progress` (0.0 is the top, 1.0 the bottom). |
| 13568–13625 | 58 | — | &mut self | 3 | 6 | `animate_editor_scroll_to_progress` | 1 await · Travel the editor to `target_progress` through the editor's own scroll tween. |
| 13627–13656 | 30 | — | &mut self | 2 | 1 | `update_scrollbar_drag` | — |
| 13658–13669 | 12 | — | &mut self | 4 | 1 | `end_scrollbar_drag` | — |
| 13671–13743 | 73 | — | &self | 4 | 4 | `render_scrollbar` | — |
| 13744–13771 | 28 | — | &mut self | 1 | 1 | `on_quick_open` | — |
| 13772–13795 | 24 | — | &mut self | 1 | 1 | `activate_global_search` | — |
| 13797–13799 | 3 | — | &mut self | 0 | 0 | `on_search_all` | — |
| 13800–13840 | 41 | — | &mut self | 3 | 4 | `spawn_external_export_target` | — |
| 13842–13845 | 4 | — | &mut self | 0 | 0 | `spawn_external_export` | — |
| 13847–13899 | 53 | — | &mut self | 6 | 8 | `on_save_note` | 1 await |
| 13901–13908 | 8 | — | &mut self | 1 | 2 | `on_undo` | — |
| 13909–13916 | 8 | — | &mut self | 1 | 2 | `on_redo` | — |
| 13918–13926 | 9 | — | &self | 0 | 0 | `formatting_targets_editor` | — |
| 13928–13951 | 24 | — | &self | 1 | 2 | `markdown_formatting_document` | The document a Markdown formatting command may edit, if there is one. |
| 13953–13975 | 23 | — | &mut self | 2 | 3 | `apply_markdown_wrap` | — |
| 13977–14002 | 26 | — | &mut self | 2 | 3 | `apply_markdown_separator` | `Cmd+Alt+H`: insert a thematic break as its own paragraph, with a blank line above and |
| 14004–14026 | 23 | — | &mut self | 2 | 3 | `apply_markdown_heading` | — |
| 14028–14055 | 28 | — | &mut self | 2 | 3 | `apply_markdown_code_block` | `Cmd+§`: fence the selection, or the current line when nothing is selected. |
| 14057–14059 | 3 | — | &mut self | 0 | 0 | `on_toggle_bold` | — |
| 14061–14063 | 3 | — | &mut self | 0 | 0 | `on_toggle_italic` | — |
| 14065–14072 | 8 | — | &mut self | 0 | 0 | `on_toggle_strikethrough` | — |
| 14074–14081 | 8 | — | &mut self | 0 | 0 | `on_toggle_inline_code` | — |
| 14083–14090 | 8 | — | &mut self | 0 | 0 | `on_toggle_code_block` | — |
| 14092–14094 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_1` | — |
| 14096–14098 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_2` | — |
| 14100–14102 | 3 | — | &mut self | 0 | 0 | `on_toggle_heading_3` | — |
| 14104–14106 | 3 | — | &mut self | 0 | 0 | `on_insert_separator` | — |
| 14107–14124 | 18 | — | &mut self | 1 | 1 | `copy_editor_selection` | — |
| 14126–14154 | 29 | — | &mut self | 2 | 1 | `cut_editor_selection` | — |
| 14156–14165 | 10 | — | &self | 1 | 1 | `vault_switcher_selected_text` | — |
| 14167–14173 | 7 | — | &self | 0 | 1 | `copy_vault_switcher_selection` | — |
| 14175–14185 | 11 | — | &mut self | 0 | 1 | `cut_vault_switcher_selection` | — |
| 14187–14195 | 9 | — | &mut self | 1 | 1 | `paste_vault_switcher_clipboard` | — |
| 14197–14203 | 7 | — | &mut self | 0 | 0 | `select_all_vault_switcher` | — |
| 14205–14213 | 9 | — | &self | 1 | 1 | `search_input_selected_text` | — |
| 14215–14221 | 7 | — | &self | 0 | 1 | `copy_search_input_selection` | — |
| 14223–14229 | 7 | — | &mut self | 0 | 1 | `cut_search_input_selection` | — |
| 14231–14237 | 7 | — | &mut self | 0 | 1 | `paste_search_input_clipboard` | — |
| 14239–14245 | 7 | — | &mut self | 0 | 0 | `select_all_search_input` | — |
| 14247–14257 | 11 | — | &mut self | 0 | 0 | `paste_editor_clipboard` | Standard paste: insert the clipboard's rich flavour as Markdown where the platform can read |
| 14259–14262 | 4 | — | &mut self | 0 | 0 | `paste_editor_clipboard_literal` | `Shift+Cmd+V`: the escape hatch that skips conversion entirely. |
| 14264–14298 | 35 | — | &mut self | 3 | 2 | `paste_editor_clipboard_inner` | — |
| 14300–14315 | 16 | — | &mut self | 1 | 1 | `select_all_editor` | — |
| 14317–14334 | 18 | — | &mut self | 6 | 6 | `on_copy` | — |
| 14335–14352 | 18 | — | &mut self | 6 | 6 | `on_cut` | — |
| 14353–14370 | 18 | — | &mut self | 6 | 6 | `on_paste` | — |
| 14371–14391 | 21 | — | &mut self | 6 | 6 | `on_paste_plain_text` | `Shift+Cmd+V`. Every input surface pastes literally here: the escape hatch is about the |
| 14392–14411 | 20 | — | &mut self | 6 | 6 | `on_select_all` | — |
| 14412–14462 | 51 | — | &mut self | 7 | 5 | `edit_history` | — |
| 14463–14480 | 18 | — | &mut self | 1 | 1 | `request_close_other_tabs` | Close the tabs "Close Others" would close, keeping `anchor`. |
| 14482–14492 | 11 | — | &mut self | 0 | 1 | `request_close_tabs_to_the_right` | Close the tabs "Close to the Right" would close, starting after `anchor`. |
| 14494–14532 | 39 | — | &mut self | 5 | 3 | `request_close_tabs` | Run a bulk close through [`Self::request_close_tab`] once per candidate. |
| 14534–14550 | 17 | — | &mut self | 2 | 2 | `toggle_tab_lock` | Flip one tab's lock and persist the strip. |
| 14552–14572 | 21 | — | &mut self | 3 | 1 | `set_tab_color` | Set or clear one tab's colour label and persist the strip. |
| 14574–14592 | 19 | — | &mut self | 2 | 2 | `move_tab_by` | Move one tab one slot left (`delta < 0`) or right. |
| 14594–14643 | 50 | — | &mut self | 7 | 5 | `request_close_tab` | — |
| 14645–14666 | 22 | — | &mut self | 2 | 4 | `close_pending_tabs_for_document` | — |
| 14668–14673 | 6 | — | &mut self | 0 | 1 | `on_close_tab` | — |
| 14675–14677 | 3 | — | &mut self | 0 | 0 | `on_next_tab` | — |
| 14679–14681 | 3 | — | &mut self | 0 | 0 | `on_previous_tab` | — |
| 14683–14697 | 15 | — | &mut self | 1 | 1 | `cycle_tab` | Focus the neighbouring tab in the strip. |
| 14699–14703 | 5 | — | &mut self | 0 | 0 | `on_new_note` | — |
| 14704–14708 | 5 | — | &mut self | 0 | 0 | `on_new_folder` | — |
| 14709–14713 | 5 | — | &self | 0 | 0 | `spawn_create` | — |
| 14715–14723 | 9 | — | &self | 1 | 1 | `context_create_parent` | — |
| 14725–14802 | 78 | — | &self | 9 | 7 | `spawn_create_with_parent` | — |
| 14804–14832 | 29 | — | &mut self | 5 | 3 | `keep_mine` | — |
| 14834–14836 | 3 | — | &mut self | 0 | 0 | `on_keep_mine` | — |
| 14838–14861 | 24 | — | &mut self | 2 | 3 | `reload_disk` | — |
| 14863–14865 | 3 | — | &mut self | 0 | 0 | `on_reload_disk` | — |
| 14867–14899 | 33 | — | &mut self | 3 | 6 | `save_copy` | 1 await |
| 14901–14903 | 3 | — | &mut self | 0 | 0 | `on_save_copy` | — |
| 14905–14933 | 29 | — | &mut self | 5 | 2 | `close_tab` | — |
| 14935–14943 | 9 | — | &mut self | 1 | 1 | `prune_unreferenced_clean_documents` | — |
| 14945–14966 | 22 | — | &mut self | 0 | 3 | `sync_session_model` | — |
| 14968–14975 | 8 | — | &mut self | 2 | 1 | `schedule_session_write` | — |
| 14977–14985 | 9 | — | &mut self | 0 | 0 | `mark_session_dirty` | — |
| 14987–15046 | 60 | — | &mut self | 10 | 5 | `maybe_persist_session` | — |
| 15048–15057 | 10 | — | &mut self | 2 | 1 | `schedule_decorations_write` | — |
| 15059–15061 | 3 | — | &mut self | 0 | 0 | `mark_decorations_dirty` | — |
| 15063–15121 | 59 | — | &mut self | 10 | 5 | `maybe_persist_decorations` | — |
| 15123–15136 | 14 | — | &mut self | 1 | 1 | `set_tree_label` | — |
| 15138–15171 | 34 | — | &mut self | 2 | 1 | `sync_tree_list_rows` | — |
| 15173–15205 | 33 | — | &mut self | 2 | 1 | `sync_flat_list_rows` | — |
| 15207–15232 | 26 | — | &mut self | 3 | 3 | `expand_tree_ancestors_for_file` | — |
| 15234–15254 | 21 | — | &mut self | 2 | 1 | `request_sidebar_reveal_for_active_file` | — |
| 15256–15283 | 28 | — | &mut self | 1 | 1 | `disable_sidebar_follow_for_manual_scroll` | A wheel or a scrollbar drag over the file list is the reader taking the scroll back. |
| 15285–15300 | 16 | — | &mut self | 1 | 1 | `apply_deferred_session_dirty` | Perform a session capture+persist a scroll handler queued instead of performing. |
| 15302–15350 | 49 | — | &mut self | 2 | 5 | `install_sidebar_scroll_handlers` | Watch the two file lists for a scroll the reader performed. |
| 15352–15373 | 22 | — | &mut self | 3 | 3 | `toggle_sidebar_follow_active` | — |
| 15375–15395 | 21 | — | &mut self | 3 | 3 | `reveal_pending_tree_file` | — |
| 15397–15413 | 17 | — | &mut self | 3 | 3 | `reveal_pending_flat_file` | — |
| 15415–15428 | 14 | — | &self | 1 | 2 | `flat_row_height` | The painted height of one flat-list row in the mode the settings currently select. |
| 15430–15519 | 90 | — | &mut self | 9 | 5 | `request_flat_previews` | 1 await · Keep the two-line flat list's preview cache warm for the rows on and near the screen. |
| 15521–15533 | 13 | — | &mut self | 1 | 2 | `restore_pending_tree_scroll` | — |
| 15535–15547 | 13 | — | &mut self | 1 | 2 | `restore_pending_flat_scroll` | — |
| 15549–15594 | 46 | — | &mut self | 5 | 3 | `capture_sidebar_view_state_model` | — |
| 15596–15608 | 13 | — | &mut self | 2 | 2 | `capture_sidebar_view_state_if_changed` | — |
| 15610–15617 | 8 | — | &self | 0 | 2 | `document_id_for_relative_path` | — |
| 15619–15633 | 15 | — | &self | 2 | 3 | `spawn_external_reconcile` | — |
| 15635–15671 | 37 | — | &mut self | 2 | 3 | `detach_removed_external_document` | — |
| 15673–15712 | 40 | — | &mut self | 4 | 3 | `remove_external_entry_now` | — |
| 15714–15735 | 22 | — | &mut self | 1 | 2 | `request_remove_external_entry` | — |
| 15737–15753 | 17 | — | &self | 3 | 2 | `managed_mirror_forced_base` | — |
| 15755–15758 | 4 | — | &mut self | 0 | 0 | `queue_managed_mirror_flush` | — |
| 15760–15770 | 11 | — | &mut self | 1 | 1 | `begin_external_remove_export` | — |
| 15772–15866 | 95 | — | &mut self | 13 | 6 | `confirm_external_close_save` | 1 await |
| 15868–16390 | 523 | — | &mut self | 28 | 11 | `render_tree` | — |
| 16392–16886 | 495 | — | &mut self | 18 | 10 | `render_flat_files` | — |
| 16888–16897 | 10 | — | &self | 0 | 2 | `ordered_activity_rail_system_keys` | — |
| 16899–16925 | 27 | — | &self | 0 | 2 | `ordered_activity_rail_plugin_commands` | — |
| 16927–16931 | 5 | — | &self | 0 | 2 | `activity_rail_insertion_line_for` | — |
| 16933–16939 | 7 | — | &mut self | 0 | 0 | `begin_activity_rail_drag` | — |
| 16941–16957 | 17 | — | &mut self | 3 | 1 | `update_activity_rail_drag` | — |
| 16959–16985 | 27 | — | &mut self | 3 | 1 | `finish_activity_rail_gesture` | Finish a rail pointer gesture over `target`. Returns true only for an ordinary click on |
| 16987–17013 | 27 | — | &mut self | 6 | 2 | `reorder_activity_rail_item` | — |
| 17015–17029 | 15 | — | &self | 0 | 0 | `render_sidebar_filter` | The sidebar: the panel only. |
| 17031–17218 | 188 | — | &self | 5 | 5 | `render_filter_field` | One filter field, as a row `row_height` tall. |
| 17220–17385 | 166 | — | &mut self | 9 | 8 | `render_sidebar` | — |
| 17387–17479 | 93 | — | &mut self | 2 | 3 | `render_right_pane` | The right pane: header, mode body, mode switcher, and the resize band on its left edge. |
| 17481–17502 | 22 | — | &self | 1 | 1 | `render_right_pane_header` | The strip at the top of the pane. |
| 17504–17518 | 15 | — | &mut self | 2 | 2 | `render_right_pane_body` | Turn the selected mode into the content the pane frames. |
| 17520–17524 | 5 | — | &mut self | 1 | 1 | `right_pane_content` | — |
| 17526–17572 | 47 | — | &mut self | 1 | 3 | `right_pane_outline` | The outline of the active note, or the reason there is none. |
| 17574–17591 | 18 | — | &self | 0 | 0 | `centre_outline_row` | Put outline row `active` in the middle of the pane. |
| 17593–17709 | 117 | — | &mut self | 5 | 6 | `render_outline_pane` | — |
| 17711–17754 | 44 | — | &mut self | 2 | 1 | `sync_outline_list_rows` | Splice the outline list to the headings currently in the note. |
| 17756–17793 | 38 | — | &mut self | 1 | 1 | `activate_outline_heading` | Jump the editor to a heading. |
| 17795–17815 | 21 | — | &self | 1 | 1 | `render_right_pane_switcher` | The mode switcher at the bottom of the pane. |
| 17817–17845 | 29 | — | &self | 1 | 3 | `right_pane_mode_button` | — |
| 17847–17886 | 40 | — | &self | 2 | 3 | `status_right_pane_toggle` | The topbar toggle, placed to the right of the editor-fullscreen control. |
| 17888–17916 | 29 | — | &self | 2 | 3 | `sidebar_follow_button` | — |
| 17918–17947 | 30 | — | &self | 1 | 3 | `tree_sort_button` | — |
| 17949–18011 | 63 | — | &self | 3 | 5 | `collapse_tree_button` | The sidebar's expand/collapse-all control. |
| 18013–18035 | 23 | — | &self | 0 | 3 | `sidebar_settings_button` | The settings entry point that used to live in the sidebar footer. |
| 18037–18056 | 20 | — | &self | 0 | 1 | `rail_search_button` | The search mode's rail entry. |
| 18058–18079 | 22 | — | &self | 0 | 1 | `rail_open_vault_button` | The file-tree mode's rail entry. |
| 18081–18096 | 16 | — | &self | 0 | 1 | `rail_flat_files_button` | — |
| 18098–18149 | 52 | — | &self | 1 | 4 | `rail_plugin_button` | A plugin command's rail entry. |
| 18151–18197 | 47 | — | &self | 3 | 3 | `rail_plugin_overflow_button` | The rail's overflow control: the arrow that opens the popup holding the plugin modes that |
| 18199–18271 | 73 | — | &self | 4 | 2 | `render_activity_rail_plugin_overflow` | The popup behind the rail's overflow arrow. |
| 18273–18301 | 29 | — | &self | 0 | 3 | `new_note_button` | — |
| 18303–18331 | 29 | — | &self | 0 | 3 | `new_folder_button` | — |
| 18333–18392 | 60 | — | &self | 0 | 3 | `top_vault_selector` | The vault selector, at the left end of the top command bar. |
| 18394–18430 | 37 | — | &self | 2 | 3 | `status_sidebar_toggle` | The sidebar toggle, at the left end of the bottom bar. |
| 18432–18517 | 86 | — | &self | 7 | 4 | `render_search_correction_strip` | — |
| 18519–18555 | 37 | — | &self | 3 | 1 | `render_search_stats_strip` | — |
| 18557–18607 | 51 | — | &mut self | 3 | 2 | `prepare_search_result_rows` | Rebuild the prepared sidebar search rows when any of their inputs changed. |
| 18609–18636 | 28 | — | &mut self | 3 | 1 | `reveal_search_results_page_when_visible` | Reveal the next page of content hits when the last loaded row is already on screen. |
| 18638–18653 | 16 | — | &mut self | 2 | 2 | `sync_search_results_list` | Keep the virtual list's item count in step with the prepared rows. |
| 18655–18672 | 18 | — | &mut self | 2 | 1 | `reveal_selected_search_result` | Scroll the selected row into view. |
| 18674–18693 | 20 | — | &mut self | 2 | 1 | `activate_search_result_row` | Open the prepared sidebar search row the user activated. |
| 18695–19131 | 437 | — | &mut self | 11 | 8 | `render_global_search` | — |
| 19133–19291 | 159 | — | &mut self | 10 | 8 | `render_document_breadcrumbs` | The breadcrumb row. `Stateful` because the row owns the read-only double click: `.id()` is what |
| 19293–19404 | 112 | — | &mut self | 1 | 3 | `render_topbar` | — |
| 19406–19630 | 225 | — | &mut self | 10 | 10 | `render_tabbar` | The tab strip, which belongs to the editor column. |
| 19632–19660 | 29 | — | &self | 1 | 4 | `render_document_more_control` | — |
| 19662–19666 | 5 | — | &self | 0 | 0 | `editor_focus_mode_active` | — |
| 19668–19693 | 26 | — | &mut self | 1 | 1 | `sync_editor_focus_mode_panels` | Keep the transient panel composition coherent with the editor's fullscreen mode. |
| 19695–19733 | 39 | — | &mut self | 4 | 2 | `toggle_editor_focus_mode` | — |
| 19735–19754 | 20 | — | &self | 0 | 0 | `render_editor_page_controls` | The editor's page navigation: one chevron up, one chevron down. |
| 19756–19804 | 49 | — | &self | 5 | 8 | `page_control` | One half of the page pair. |
| 19806–19829 | 24 | — | &self | 1 | 3 | `render_editor_focus_control` | — |
| 19831–19859 | 29 | — | &self | 2 | 3 | `history_button` | — |
| 19861–19977 | 117 | — | &mut self | 15 | 8 | `sync_editor_list` | — |
| 19979–20047 | 69 | — | &mut self | 6 | 6 | `scroll_editor_to_top` | 1 await |
| 20049–20069 | 21 | — | &mut self | 2 | 1 | `finish_scroll_editor_to_top` | — |
| 20071–20100 | 30 | — | &mut self | 1 | 1 | `scroll_editor_to_bottom` | Jump the editor to the very bottom of the document — the `Shift` half of the page-down control. |
| 20102–20270 | 169 | — | &mut self | 16 | 6 | `prepare_editor_surface` | — |
| 20272–20354 | 83 | — | &mut self | 7 | 3 | `render_editor` | — |
| 20356–20370 | 15 | — | &mut self | 1 | 1 | `focus_find_field` | Move input focus to one of the find bar's fields, opening the replace row when the |
| 20372–20378 | 7 | — | &self | 2 | 1 | `find_field_text` | The text of one find field, without moving focus. |
| 20380–20414 | 35 | — | &self | 2 | 2 | `find_input_byte_for_point` | The byte offset in one find field that lies under `point`. |
| 20416–20445 | 30 | — | &mut self | 3 | 5 | `begin_find_field_pointer` | Press inside one find field: focus it, then place the caret, extend the existing selection |
| 20447–20471 | 25 | — | &mut self | 2 | 1 | `update_find_field_drag` | Extend a find-field selection while the left button is held, which is what makes the |
| 20473–20600 | 128 | — | &self | 8 | 2 | `render_find_field` | One of the find bar's two single-line fields. |
| 20602–21073 | 472 | — | &mut self | 19 | 4 | `render_find_in_file` | The in-note find bar. |
| 21075–21132 | 58 | — | &mut self | 0 | 1 | `render_conflict_banner` | — |
| 21134–21148 | 15 | — | &self | 1 | 2 | `status_bar_inset` | The bottom inset a floating surface needs so it clears the bottom bar. |
| 21150–21282 | 133 | — | &mut self | 1 | 4 | `render_status` | The bottom bar: the sidebar toggle and the mode rail on the left, the file readouts and the |
| 21284–21328 | 45 | — | &self | 10 | 2 | `render_activity_rail` | The horizontal mode rail that sits at the left end of the bottom bar. |
| 21330–21383 | 54 | — | &self | 3 | 4 | `rail_button` | One control in the horizontal mode rail. |
| 21385–21458 | 74 | — | &self | 1 | 2 | `render_spotlight_row` | A palette row whose title is a file name, a folder name or a command title. |
| 21460–21555 | 96 | — | &self | 1 | 2 | `render_spotlight_content_row` | — |
| 21557–21565 | 9 | — | &self | 0 | 0 | `render_spotlight_section_header` | — |
| 21567–22049 | 483 | — | &mut self | 41 | 7 | `render_spotlight` | — |
| 22051–22133 | 83 | — | &self | 3 | 2 | `render_vault_switcher_search_field` | The vault switcher's name filter, rendered as the popup's header row. |
| 22135–22321 | 187 | — | &mut self | 12 | 5 | `render_vault_switcher` | — |
| 22323–22330 | 8 | — | &self | 4 | 1 | `font_family_for_target` | — |
| 22332–22350 | 19 | — | &mut self | 4 | 2 | `adjust_font_size` | — |
| 22352–22367 | 16 | — | &mut self | 4 | 1 | `set_font_family` | — |
| 22369–22379 | 11 | — | &mut self | 1 | 2 | `apply_editor_font_preset` | — |
| 22381–22421 | 41 | — | &self | 0 | 2 | `settings_font_button` | — |
| 22423–22563 | 141 | — | &mut self | 3 | 6 | `render_font_picker` | — |
| 22565–22589 | 25 | — | — | 0 | 1 | `settings_button` | — |
| 22591–22619 | 29 | — | &self | 2 | 2 | `settings_nav_item` | — |
| 22621–22653 | 33 | — | — | 0 | 0 | `settings_row` | — |
| 22655–23386 | 732 | — | &mut self | 17 | 5 | `render_settings_content` | — |
| 23388–23529 | 142 | — | &mut self | 1 | 1 | `render_settings_overlay` | — |
| 23531–23598 | 68 | — | &mut self | 4 | 3 | `render_spell_suggestion_menu` | — |

<a id="f0-at-23601"></a>

#### `impl Drop for WorkspaceWindow` — lines 23601–23630 · 30 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 23602–23629 | 28 | — | &mut self | 4 | 1 | `drop` | — |

<a id="f0-at-23632"></a>

#### `impl EntityInputHandler for WorkspaceWindow` — lines 23632–24147 · 516 lines · 8 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 23633–23683 | 51 | — | &mut self | 5 | 2 | `text_for_range` | — |
| 23685–23750 | 66 | — | &mut self | 6 | 2 | `selected_text_range` | — |
| 23752–23789 | 38 | — | &self | 5 | 2 | `marked_text_range` | — |
| 23791–23814 | 24 | — | &mut self | 4 | 1 | `unmark_text` | — |
| 23816–23887 | 72 | — | &mut self | 11 | 4 | `replace_text_in_range` | — |
| 23889–23983 | 95 | — | &mut self | 12 | 3 | `replace_and_mark_text_in_range` | — |
| 23985–24081 | 97 | — | &mut self | 3 | 4 | `bounds_for_range` | — |
| 24083–24146 | 64 | — | &mut self | 5 | 3 | `character_index_for_point` | — |

<a id="f0-at-24149"></a>

#### `impl Focusable for WorkspaceWindow` — lines 24149–24153 · 5 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 24150–24152 | 3 | — | &self | 0 | 0 | `focus_handle` | — |

<a id="f0-at-24161"></a>

#### `impl Render for EditorSurface` — lines 24161–24926 · 766 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 24162–24925 | 764 | — | &mut self | 31 | 7 | `render` | — |

<a id="f0-at-24928"></a>

#### `impl Render for WorkspaceWindow` — lines 24928–25167 · 240 lines · 1 items

| Lines | Len | Vis | Recv | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 24929–25166 | 238 | — | &mut self | 5 | 3 | `render` | — |

<a id="f0-traits"></a>

### Traits

_No trait definitions._

<a id="f0-fns"></a>

### Free functions

1 top-level `fn`s — helpers that belong to no type. They are the easiest extraction
targets and the easiest things to move into a module.

| Lines | Len | Vis | Br | Dep | Name | Doc / notes |
| --- | ---: | --- | ---: | ---: | --- | --- |
| 845–859 | 15 | — | 0 | 1 | `plugin_manifest_color` | — |

<a id="f0-types"></a>

### Types

| Lines | Len | Vis | Kind | Name | Members | Derives | Doc |
| --- | ---: | --- | --- | --- | ---: | --- | --- |
| 655–667 | 13 | — | struct | `FlatPreviewEntry` | 2 | — | One file's cached text preview for the two-line flat list. |
| 675–680 | 6 | — | enum | `RenameSurface` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 682–693 | 12 | — | struct | `RenameEdit` | 8 | Clone, Debug | — |
| 695–700 | 6 | — | struct | `ExpectedSelfRename` | 3 | Clone, Debug | — |
| 702–721 | 20 | — | struct | `PendingRenamePreview` | 4 | Clone, Debug | The name a rename keeps showing while its filesystem operation is in flight. |
| 723–734 | 12 | — | struct | `PendingGitRenameDecision` | 9 | Clone, Debug | — |
| 736–742 | 7 | — | struct | `GitRenameInFlight` | 4 | Clone, Debug | — |
| 747–751 | 5 | — | struct | `PendingSpellSuggestion` | 2 | Clone, Debug | — |
| 753–762 | 10 | — | struct | `SpellSuggestionMenu` | 7 | Clone, Debug | — |
| 764–768 | 5 | — | enum | `NavigationDisposition` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 770–780 | 11 | — | enum | `SettingsSection` | 8 | Clone, Copy, Debug, PartialEq, Eq | — |
| 823–829 | 7 | — | enum | `FontSettingTarget` | 4 | Clone, Copy, Debug, PartialEq, Eq | — |
| 861–869 | 9 | — | enum | `ScrollbarKind` | 4 | Clone, Copy, Debug, PartialEq, Eq | — |
| 871–875 | 5 | — | struct | `ScrollbarDrag` | 2 | Clone, Copy, Debug | — |
| 877–884 | 8 | — | struct | `MinimapPointerGesture` | 3 | Clone, Copy, Debug | — |
| 886–890 | 5 | — | enum | `SidebarFileView` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 892–897 | 6 | — | enum | `SidebarPanelMode` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 899–905 | 7 | — | struct | `TreeDragState` | 4 | Clone, Copy, Debug | — |
| 907–911 | 5 | — | enum | `ActivityRailSection` | 2 | Clone, Copy, Debug, PartialEq, Eq | — |
| 913–917 | 5 | — | struct | `ActivityRailItem` | 2 | Clone, Debug, PartialEq, Eq | — |
| 919–924 | 6 | — | struct | `ActivityRailDragState` | 3 | Clone, Debug | — |
| 935–953 | 19 | — | enum | `FileOperationKind` | 4 | Clone, Debug | — |
| 975–979 | 5 | — | struct | `PendingFileOperation` | 2 | Clone, Debug | — |
| 981–985 | 5 | — | struct | `PendingVaultSwitch` | 3 | — | — |
| 987–992 | 6 | — | struct | `EditorShapedLineLayout` | 3 | Clone | — |
| 994–998 | 5 | — | enum | `EditorTextLayout` | 2 | Clone | — |
| 1239–1250 | 12 | — | struct | `EditorBlockLayout` | 5 | Clone | — |
| 1261–1276 | 16 | — | struct | `EditorPointerRowLayout` | 6 | Clone | — |
| 1278–1285 | 8 | — | struct | `EditorPointerCellLayout` | 3 | Clone | One cell of a rendered Markdown table row, as the pointer needs it: where the cell was pa… |
| 1287–1298 | 12 | — | struct | `EditorDragAutoscroll` | 3 | Clone, Copy, Debug | The edge-autoscroll that keeps a drag-selection growing while the pointer is held at (or… |
| 1300–1312 | 13 | — | struct | `PendingEditorBlockLayout` | 3 | Clone | — |
| 1326–1332 | 7 | — | struct | `PendingTransformPreview` | 2 | Clone, Debug | — |
| 1334–1338 | 5 | — | struct | `PluginCommandChoice` | 2 | Clone, Debug | — |
| 1340–1350 | 11 | — | struct | `PluginCommandPicker` | 4 | Clone, Debug | — |
| 1352–1358 | 7 | — | struct | `EditorFontMetricsCache` | 4 | Clone, Debug | — |
| 1360–1367 | 8 | — | struct | `EditorPreparedBlockKey` | 5 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 1369–1372 | 4 | — | struct | `EditorPreparedBlockCacheEntry` | 2 | — | — |
| 1374–1379 | 6 | — | struct | `EditorPreparedBlockCache` | 3 | Default | — |
| 1381–1385 | 5 | — | struct | `EditorShapedLineKey` | 2 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 1387–1390 | 4 | — | struct | `EditorShapedLineCacheEntry` | 2 | — | — |
| 1392–1397 | 6 | — | struct | `EditorShapedLineCache` | 3 | Default | — |
| 1399–1404 | 6 | — | struct | `EditorNumberShapeKey` | 3 | Clone, Copy, Debug, PartialEq, Eq, Hash | — |
| 1406–1409 | 4 | — | struct | `EditorNumberShapeCacheEntry` | 2 | — | — |
| 1411–1416 | 6 | — | struct | `EditorNumberShapeCache` | 3 | Default | — |
| 1418–1423 | 6 | — | struct | `EditorTableMetrics` | 2 | — | Measured pixel widths of one table's columns: the CSS *min-content* and *max-content* wid… |
| 1425–1429 | 5 | — | struct | `EditorTableMetricsEntry` | 3 | — | — |
| 1431–1441 | 11 | — | struct | `EditorTableMetricsCache` | 1 | Default | Caches [`EditorTableMetrics`] per table and per typography. |
| 1687–1694 | 8 | — | struct | `EditorTypographySignature` | 5 | Clone, Debug, PartialEq, Eq | — |
| 1696–1708 | 13 | — | struct | `EditorSurface` | 11 | — | — |
| 1804–1811 | 8 | — | struct | `TreeProjectionCache` | 6 | — | — |
| 1813–1818 | 6 | — | struct | `QueuedTtsRender` | 3 | Clone, Debug | — |
| 1820–1824 | 5 | — | struct | `PendingTtsConsent` | 2 | Clone | — |
| 1826–1833 | 8 | — | enum | `PendingTtsAction` | 2 | Clone | — |
| 1835–1841 | 7 | — | struct | `PendingReadAloudDocumentChange` | 4 | Clone, Copy, Debug | — |
| 1843–1877 | 35 | — | struct | `EditorScrollRequest` | 5 | Clone, Copy, Debug | A queued editor scroll: which source line to bring into view, and where in the viewport it |
| 1879–1896 | 18 | — | enum | `EditorPageTurn` | 3 | Clone, Copy, Debug, Default, PartialEq, Eq | Where a page turn is in its life. |
| 1898–1909 | 12 | — | struct | `CodeCopyConfirmation` | 3 | Clone, Copy, Debug, PartialEq, Eq | A code block whose copy control is showing its confirmation. |
| 1921–1936 | 16 | — | struct | `ReplaceUndoReveal` | 3 | Clone, Copy, Debug | Where a single find-bar replacement wrote, and the revision it produced. |
| 1938–2330 | 393 | pub | struct | `WorkspaceWindow` | 187 | — | — |
| 2332–2341 | 10 | — | enum | `LinkDestination` | 2 | — | What a link under the caret resolves to, decided while the document is still borrowed. |
| 25181–25186 | 6 | — | enum | `RenameWordClass` | 3 | Clone, Copy, Debug, PartialEq, Eq | — |
| 25197–25209 | 13 | — | struct | `EditorScrollbarFrameUnits` | 4 | Clone, Copy, Debug | One frame of editor scrollbar and minimap-viewport geometry, resolved from a single autho… |
| 25211–25233 | 23 | — | enum | `EditorPositionAuthority` | 2 | Clone, Copy, Debug, PartialEq, Eq | Which source names the viewport's **top** this frame. |

<a id="f0-members"></a>

### Struct fields and enum variants

Every field and variant, in file order. A struct whose fields are only used together is
a candidate to move out whole; a struct read field-by-field across the file is the one
that keeps everything coupled.

| Owner | Kind | Name | Type | Line | Vis | Doc |
| --- | --- | --- | --- | ---: | --- | --- |
| `FlatPreviewEntry` struct | field | `modified` | `Option<SystemTime>` | 663 | — | — |
| `FlatPreviewEntry` struct | field | `preview` | `Option<SharedString>` | 664 | — | The single-line preview, or `None` when the file could not be read at all. A failure is c… |
| `RenameSurface` enum | variant | `Tree` | — | 677 | — | — |
| `RenameSurface` enum | variant | `Flat` | — | 678 | — | — |
| `RenameSurface` enum | variant | `Header` | — | 679 | — | — |
| `RenameEdit` struct | field | `file_id` | `FileId` | 684 | — | — |
| `RenameEdit` struct | field | `relative_path` | `inkvault_core::VaultRelativePath` | 685 | — | — |
| `RenameEdit` struct | field | `original_value` | `String` | 686 | — | — |
| `RenameEdit` struct | field | `value` | `String` | 687 | — | — |
| `RenameEdit` struct | field | `cursor` | `usize` | 688 | — | — |
| `RenameEdit` struct | field | `selection_anchor` | `Option<usize>` | 689 | — | — |
| `RenameEdit` struct | field | `surface` | `RenameSurface` | 690 | — | — |
| `RenameEdit` struct | field | `focus_editor_after_commit` | `bool` | 691 | — | Header-only Tab intent: commit the normalized rename, then place the caret at source star… |
| `ExpectedSelfRename` struct | field | `from` | `VaultRelativePath` | 697 | — | — |
| `ExpectedSelfRename` struct | field | `to` | `VaultRelativePath` | 698 | — | — |
| `ExpectedSelfRename` struct | field | `allow_reverse` | `bool` | 699 | — | — |
| `PendingRenamePreview` struct | field | `file_id` | `FileId` | 714 | — | — |
| `PendingRenamePreview` struct | field | `to` | `VaultRelativePath` | 715 | — | The destination path; the preview retires once the tree carries this. |
| `PendingRenamePreview` struct | field | `label` | `String` | 717 | — | The sidebar label. A file keeps its extension, a folder is the new name verbatim. |
| `PendingRenamePreview` struct | field | `stem` | `String` | 719 | — | The stem the editor's virtual title draws. |
| `PendingGitRenameDecision` struct | field | `generation` | `u64` | 725 | — | — |
| `PendingGitRenameDecision` struct | field | `file_id` | `FileId` | 726 | — | — |
| `PendingGitRenameDecision` struct | field | `surface` | `RenameSurface` | 727 | — | — |
| `PendingGitRenameDecision` struct | field | `original_value` | `String` | 728 | — | — |
| `PendingGitRenameDecision` struct | field | `from` | `VaultRelativePath` | 729 | — | — |
| `PendingGitRenameDecision` struct | field | `to` | `VaultRelativePath` | 730 | — | — |
| `PendingGitRenameDecision` struct | field | `new_stem` | `String` | 731 | — | — |
| `PendingGitRenameDecision` struct | field | `checking` | `bool` | 732 | — | — |
| `PendingGitRenameDecision` struct | field | `focus_editor_after_commit` | `bool` | 733 | — | — |
| `GitRenameInFlight` struct | field | `generation` | `u64` | 738 | — | — |
| `GitRenameInFlight` struct | field | `from` | `VaultRelativePath` | 739 | — | — |
| `GitRenameInFlight` struct | field | `to` | `VaultRelativePath` | 740 | — | — |
| `GitRenameInFlight` struct | field | `baseline` | `VaultTreeSnapshot` | 741 | — | — |
| `PendingSpellSuggestion` struct | field | `request` | `SpellSuggestionRequest` | 749 | — | — |
| `PendingSpellSuggestion` struct | field | `anchor` | `Point<Pixels>` | 750 | — | — |
| `SpellSuggestionMenu` struct | field | `document_id` | `DocumentId` | 755 | — | — |
| `SpellSuggestionMenu` struct | field | `revision` | `Revision` | 756 | — | — |
| `SpellSuggestionMenu` struct | field | `source_range` | `Range<SourceOffset>` | 757 | — | — |
| `SpellSuggestionMenu` struct | field | `word` | `String` | 758 | — | — |
| `SpellSuggestionMenu` struct | field | `suggestions` | `Arc<[String]>` | 759 | — | — |
| `SpellSuggestionMenu` struct | field | `selected_index` | `usize` | 760 | — | — |
| `SpellSuggestionMenu` struct | field | `anchor` | `Point<Pixels>` | 761 | — | — |
| `NavigationDisposition` enum | variant | `CurrentTab` | — | 766 | — | — |
| `NavigationDisposition` enum | variant | `NewTab` | — | 767 | — | — |
| `SettingsSection` enum | variant | `General` | — | 772 | — | — |
| `SettingsSection` enum | variant | `Appearance` | — | 773 | — | — |
| `SettingsSection` enum | variant | `Interface` | — | 774 | — | — |
| `SettingsSection` enum | variant | `Editor` | — | 775 | — | — |
| `SettingsSection` enum | variant | `FilesAndLinks` | — | 776 | — | — |
| `SettingsSection` enum | variant | `Hotkeys` | — | 777 | — | — |
| `SettingsSection` enum | variant | `CorePlugins` | — | 778 | — | — |
| `SettingsSection` enum | variant | `CommunityPlugins` | — | 779 | — | — |
| `FontSettingTarget` enum | variant | `Interface` | — | 825 | — | — |
| `FontSettingTarget` enum | variant | `Tree` | — | 826 | — | — |
| `FontSettingTarget` enum | variant | `Editor` | — | 827 | — | — |
| `FontSettingTarget` enum | variant | `Code` | — | 828 | — | — |
| `ScrollbarKind` enum | variant | `Tree` | — | 863 | — | — |
| `ScrollbarKind` enum | variant | `Editor` | — | 864 | — | — |
| `ScrollbarKind` enum | variant | `GitHistory` | — | 865 | — | — |
| `ScrollbarKind` enum | variant | `RightPane` | — | 866 | — | The right pane's outline list. A separate kind rather than a reuse of `Tree` because the… |
| `ScrollbarDrag` struct | field | `kind` | `ScrollbarKind` | 873 | — | — |
| `ScrollbarDrag` struct | field | `pointer_delta` | `f32` | 874 | — | — |
| `MinimapPointerGesture` struct | field | `press_y` | `f32` | 879 | — | — |
| `MinimapPointerGesture` struct | field | `grab_offset_fraction` | `f32` | 880 | — | Where in the band the reader took hold, as a panel fraction. The drag keeps that point un… |
| `MinimapPointerGesture` struct | field | `dragging` | `bool` | 883 | — | — |
| `SidebarFileView` enum | variant | `Tree` | — | 888 | — | — |
| `SidebarFileView` enum | variant | `Flat` | — | 889 | — | — |
| `SidebarPanelMode` enum | variant | `Tree` | — | 894 | — | — |
| `SidebarPanelMode` enum | variant | `FlatFiles` | — | 895 | — | — |
| `SidebarPanelMode` enum | variant | `GitChanges` | — | 896 | — | — |
| `TreeDragState` struct | field | `file_id` | `FileId` | 901 | — | — |
| `TreeDragState` struct | field | `origin` | `Point<Pixels>` | 902 | — | — |
| `TreeDragState` struct | field | `dragging` | `bool` | 903 | — | — |
| `TreeDragState` struct | field | `view` | `SidebarFileView` | 904 | — | — |
| `ActivityRailSection` enum | variant | `System` | — | 909 | — | — |
| `ActivityRailSection` enum | variant | `Community` | — | 910 | — | — |
| `ActivityRailItem` struct | field | `section` | `ActivityRailSection` | 915 | — | — |
| `ActivityRailItem` struct | field | `key` | `String` | 916 | — | — |
| `ActivityRailDragState` struct | field | `item` | `ActivityRailItem` | 921 | — | — |
| `ActivityRailDragState` struct | field | `origin` | `Point<Pixels>` | 922 | — | — |
| `ActivityRailDragState` struct | field | `dragging` | `bool` | 923 | — | — |
| `FileOperationKind` enum | variant | `Rename` | `{ from: VaultRelativePath, new_stem: String }` | 937 | — | — |
| `FileOperationKind` enum | variant | `GitRename` | `{ from: VaultRelativePath, to: VaultRelativePath }` | 941 | — | — |
| `FileOperationKind` enum | variant | `Move` | `{ from: VaultRelativePath, destination: Option<VaultRelativePath> }` | 945 | — | — |
| `FileOperationKind` enum | variant | `Trash` | `{ from: VaultRelativePath, affected_files: Vec<FileId> }` | 949 | — | — |
| `PendingFileOperation` struct | field | `kind` | `FileOperationKind` | 977 | — | — |
| `PendingFileOperation` struct | field | `waiting_for_save` | `HashSet<DocumentId>` | 978 | — | — |
| `PendingVaultSwitch` struct | field | `path` | `std::path::PathBuf` | 982 | — | — |
| `PendingVaultSwitch` struct | field | `window` | `AnyWindowHandle` | 983 | — | — |
| `PendingVaultSwitch` struct | field | `waiting_for_save` | `HashSet<DocumentId>` | 984 | — | — |
| `EditorShapedLineLayout` struct | field | `line` | `Arc<ShapedLine>` | 989 | — | — |
| `EditorShapedLineLayout` struct | field | `bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 990 | — | — |
| `EditorShapedLineLayout` struct | field | `line_height` | `Pixels` | 991 | — | — |
| `EditorTextLayout` enum | variant | `Rich` | `(TextLayout)` | 996 | — | — |
| `EditorTextLayout` enum | variant | `Shaped` | `(EditorShapedLineLayout)` | 997 | — | — |
| `EditorBlockLayout` struct | field | `map` | `Arc<DisplayMap>` | 1241 | — | Keep the immutable display-map owner instead of cloning a `VisualBlock` (and all of its |
| `EditorBlockLayout` struct | field | `block_index` | `usize` | 1244 | — | — |
| `EditorBlockLayout` struct | field | `line_index` | `usize` | 1245 | — | — |
| `EditorBlockLayout` struct | field | `layout` | `EditorTextLayout` | 1246 | — | — |
| `EditorBlockLayout` struct | field | `visible_offset` | `usize` | 1247 | — | Byte offset in the block's visible text where this shaped layout begins. Hanging-list |
| `EditorPointerRowLayout` struct | field | `bounds` | `Bounds<Pixels>` | 1263 | — | — |
| `EditorPointerRowLayout` struct | field | `block_index` | `usize` | 1264 | — | — |
| `EditorPointerRowLayout` struct | field | `line_index` | `usize` | 1265 | — | — |
| `EditorPointerRowLayout` struct | field | `layout` | `Option<EditorTextLayout>` | 1266 | — | — |
| `EditorPointerRowLayout` struct | field | `visible_offset` | `usize` | 1267 | — | — |
| `EditorPointerRowLayout` struct | field | `cells` | `Rc<RefCell<Vec<EditorPointerCellLayout>>>` | 1268 | — | One entry per cell of a rendered Markdown table row, in column order; empty otherwise. |
| `EditorPointerCellLayout` struct | field | `bounds` | `Bounds<Pixels>` | 1282 | — | — |
| `EditorPointerCellLayout` struct | field | `layout` | `EditorTextLayout` | 1283 | — | — |
| `EditorPointerCellLayout` struct | field | `visible_offset` | `usize` | 1284 | — | — |
| `EditorDragAutoscroll` struct | field | `velocity` | `f32` | 1291 | — | Signed pixels per tick; positive scrolls the document forward (the viewport moves down). |
| `EditorDragAutoscroll` struct | field | `pointer` | `Point<Pixels>` | 1293 | — | The pointer position the selection keeps being extended to. The pointer does not have to… |
| `EditorDragAutoscroll` struct | field | `generation` | `u64` | 1296 | — | Identifies the owning gesture; a newer gesture retires an older task. |
| `PendingEditorBlockLayout` struct | field | `layout` | `Option<EditorTextLayout>` | 1302 | — | The row's own text layout, when the row is one run of text. `None` for a rendered Markdown |
| `PendingEditorBlockLayout` struct | field | `visible_offset` | `usize` | 1305 | — | — |
| `PendingEditorBlockLayout` struct | field | `cells` | `Rc<RefCell<Vec<EditorPointerCellLayout>>>` | 1306 | — | One entry per cell of a rendered Markdown table row; empty for every other row. |
| `PendingTransformPreview` struct | field | `plan` | `TransformPlan` | 1328 | — | — |
| `PendingTransformPreview` struct | field | `rows` | `Arc<[crate::plugins::transform::TransformPreviewRow]>` | 1329 | — | Aligned side-by-side rows. One row is one *change*, so a deleted line carries a `None` af… |
| `PluginCommandChoice` struct | field | `id` | `String` | 1336 | — | — |
| `PluginCommandChoice` struct | field | `title` | `String` | 1337 | — | — |
| `PluginCommandPicker` struct | field | `plugin_id` | `String` | 1342 | — | — |
| `PluginCommandPicker` struct | field | `plugin_name` | `String` | 1343 | — | — |
| `PluginCommandPicker` struct | field | `target_file_name` | `Option<String>` | 1344 | — | Full file name of the document the chosen command will transform. |
| `PluginCommandPicker` struct | field | `commands` | `Vec<PluginCommandChoice>` | 1349 | — | — |
| `EditorFontMetricsCache` struct | field | `family` | `String` | 1354 | — | — |
| `EditorFontMetricsCache` struct | field | `pixel_size` | `f32` | 1355 | — | — |
| `EditorFontMetricsCache` struct | field | `ch_advance` | `f32` | 1356 | — | — |
| `EditorFontMetricsCache` struct | field | `space_advance` | `f32` | 1357 | — | — |
| `EditorPreparedBlockKey` struct | field | `document_id` | `DocumentId` | 1362 | — | — |
| `EditorPreparedBlockKey` struct | field | `revision` | `Revision` | 1363 | — | — |
| `EditorPreparedBlockKey` struct | field | `projection_generation` | `u64` | 1364 | — | — |
| `EditorPreparedBlockKey` struct | field | `block_index` | `usize` | 1365 | — | — |
| `EditorPreparedBlockKey` struct | field | `theme_generation` | `u64` | 1366 | — | — |
| `EditorPreparedBlockCacheEntry` struct | field | `prepared` | `Arc<editor_block::PreparedBlock>` | 1370 | — | — |
| `EditorPreparedBlockCacheEntry` struct | field | `stamp` | `u64` | 1371 | — | — |
| `EditorPreparedBlockCache` struct | field | `entries` | `HashMap<EditorPreparedBlockKey, EditorPreparedBlockCacheEntry>` | 1376 | — | — |
| `EditorPreparedBlockCache` struct | field | `lru` | `VecDeque<(EditorPreparedBlockKey, u64)>` | 1377 | — | — |
| `EditorPreparedBlockCache` struct | field | `clock` | `u64` | 1378 | — | — |
| `EditorShapedLineKey` struct | field | `prepared` | `EditorPreparedBlockKey` | 1383 | — | — |
| `EditorShapedLineKey` struct | field | `typography_generation` | `u64` | 1384 | — | — |
| `EditorShapedLineCacheEntry` struct | field | `line` | `Arc<ShapedLine>` | 1388 | — | — |
| `EditorShapedLineCacheEntry` struct | field | `stamp` | `u64` | 1389 | — | — |
| `EditorShapedLineCache` struct | field | `entries` | `HashMap<EditorShapedLineKey, EditorShapedLineCacheEntry>` | 1394 | — | — |
| `EditorShapedLineCache` struct | field | `lru` | `VecDeque<(EditorShapedLineKey, u64)>` | 1395 | — | — |
| `EditorShapedLineCache` struct | field | `clock` | `u64` | 1396 | — | — |
| `EditorNumberShapeKey` struct | field | `value` | `usize` | 1401 | — | — |
| `EditorNumberShapeKey` struct | field | `typography_generation` | `u64` | 1402 | — | — |
| `EditorNumberShapeKey` struct | field | `theme_generation` | `u64` | 1403 | — | — |
| `EditorNumberShapeCacheEntry` struct | field | `line` | `Arc<ShapedLine>` | 1407 | — | — |
| `EditorNumberShapeCacheEntry` struct | field | `stamp` | `u64` | 1408 | — | — |
| `EditorNumberShapeCache` struct | field | `entries` | `HashMap<EditorNumberShapeKey, EditorNumberShapeCacheEntry>` | 1413 | — | — |
| `EditorNumberShapeCache` struct | field | `lru` | `VecDeque<(EditorNumberShapeKey, u64)>` | 1414 | — | — |
| `EditorNumberShapeCache` struct | field | `clock` | `u64` | 1415 | — | — |
| `EditorTableMetrics` struct | field | `min` | `Vec<f32>` | 1421 | — | — |
| `EditorTableMetrics` struct | field | `max` | `Vec<f32>` | 1422 | — | — |
| `EditorTableMetricsEntry` struct | field | `columns` | `Arc<MarkdownTableColumns>` | 1426 | — | — |
| `EditorTableMetricsEntry` struct | field | `typography_generation` | `u64` | 1427 | — | — |
| `EditorTableMetricsEntry` struct | field | `metrics` | `Arc<EditorTableMetrics>` | 1428 | — | — |
| `EditorTableMetricsCache` struct | field | `entries` | `Vec<EditorTableMetricsEntry>` | 1440 | — | — |
| `EditorTypographySignature` struct | field | `editor_font_family` | `String` | 1689 | — | — |
| `EditorTypographySignature` struct | field | `code_font_family` | `String` | 1690 | — | — |
| `EditorTypographySignature` struct | field | `font_size_bits` | `u32` | 1691 | — | — |
| `EditorTypographySignature` struct | field | `ui_zoom_bits` | `u32` | 1692 | — | — |
| `EditorTypographySignature` struct | field | `reading_mode` | `bool` | 1693 | — | — |
| `EditorSurface` struct | field | `workspace` | `WeakEntity<WorkspaceWindow>` | 1697 | — | — |
| `EditorSurface` struct | field | `font_metrics_cache` | `Option<EditorFontMetricsCache>` | 1698 | — | — |
| `EditorSurface` struct | field | `prepared_blocks` | `Rc<RefCell<EditorPreparedBlockCache>>` | 1699 | — | — |
| `EditorSurface` struct | field | `shaped_lines` | `Rc<RefCell<EditorShapedLineCache>>` | 1700 | — | — |
| `EditorSurface` struct | field | `number_lines` | `Rc<RefCell<EditorNumberShapeCache>>` | 1701 | — | — |
| `EditorSurface` struct | field | `table_metrics` | `Rc<RefCell<EditorTableMetricsCache>>` | 1702 | — | — |
| `EditorSurface` struct | field | `viewport_scene` | `crate::ui::editor_viewport_paint::ViewportScene` | 1703 | — | — |
| `EditorSurface` struct | field | `last_projection` | `Option<Arc<DisplayMap>>` | 1704 | — | — |
| `EditorSurface` struct | field | `projection_generation` | `u64` | 1705 | — | — |
| `EditorSurface` struct | field | `typography_signature` | `Option<EditorTypographySignature>` | 1706 | — | — |
| `EditorSurface` struct | field | `typography_generation` | `u64` | 1707 | — | — |
| `TreeProjectionCache` struct | field | `tree_version` | `u64` | 1805 | — | — |
| `TreeProjectionCache` struct | field | `tree_nodes` | `Arc<[inkvault_core::vault::VaultNode]>` | 1806 | — | — |
| `TreeProjectionCache` struct | field | `sort_mode` | `TreeSortMode` | 1807 | — | — |
| `TreeProjectionCache` struct | field | `expanded_epoch` | `u64` | 1808 | — | — |
| `TreeProjectionCache` struct | field | `manual_epoch` | `u64` | 1809 | — | — |
| `TreeProjectionCache` struct | field | `rows` | `Arc<[VisibleTreeRow]>` | 1810 | — | — |
| `QueuedTtsRender` struct | field | `file_name` | `String` | 1815 | — | — |
| `QueuedTtsRender` struct | field | `total` | `usize` | 1816 | — | — |
| `QueuedTtsRender` struct | field | `request` | `RecordingRequest` | 1817 | — | — |
| `PendingTtsConsent` struct | field | `backend` | `PluginTtsBackend` | 1822 | — | — |
| `PendingTtsConsent` struct | field | `action` | `PendingTtsAction` | 1823 | — | — |
| `PendingTtsAction` enum | variant | `Playback` | `(inkvault_core::speech::SpeechPlan)` | 1828 | — | — |
| `PendingTtsAction` enum | variant | `Recording` | `{ plan: inkvault_core::speech::SpeechPlan, file_name: String }` | 1829 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `document_id` | `DocumentId` | 1837 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `observed_revision` | `Revision` | 1838 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `resume_source` | `SourceOffset` | 1839 | — | — |
| `PendingReadAloudDocumentChange` struct | field | `resume_after_keep` | `bool` | 1840 | — | — |
| `EditorScrollRequest` struct | field | `source_line` | `usize` | 1851 | — | — |
| `EditorScrollRequest` struct | field | `centred` | `bool` | 1852 | — | Land the line in the middle of the viewport instead of against its top edge. A find hit r… |
| `EditorScrollRequest` struct | field | `centre_offset` | `Option<usize>` | 1856 | — | The source byte whose **visual row** has to end up centred, for a centred request that is… |
| `EditorScrollRequest` struct | field | `landing` | `Option<ListOffset>` | 1861 | — | Land *exactly* here on the final frame, instead of on the line the interpolation ends at. |
| `EditorScrollRequest` struct | field | `path` | `Option<EditorPagePath>` | 1868 | — | The straight pixel line a page turn travels, when the turn has one to travel. |
| `EditorPageTurn` enum | variant | `Idle` | — | 1889 | — | No page turn in flight. |
| `EditorPageTurn` enum | variant | `Travelling` | — | 1892 | — | The tween is running. |
| `EditorPageTurn` enum | variant | `Landed` | — | 1894 | — | The tween has landed and the history has not been settled against the real position yet. |
| `CodeCopyConfirmation` struct | field | `document_id` | `DocumentId` | 1906 | — | — |
| `CodeCopyConfirmation` struct | field | `block_index` | `usize` | 1907 | — | — |
| `CodeCopyConfirmation` struct | field | `token` | `u64` | 1908 | — | — |
| `ReplaceUndoReveal` struct | field | `document_id` | `DocumentId` | 1933 | — | — |
| `ReplaceUndoReveal` struct | field | `revision` | `Revision` | 1934 | — | — |
| `ReplaceUndoReveal` struct | field | `offset` | `SourceOffset` | 1935 | — | — |
| `WorkspaceWindow` struct | field | `app` | `AppModel` | 1939 | — | — |
| `WorkspaceWindow` struct | field | `vault` | `VaultModel` | 1940 | — | — |
| `WorkspaceWindow` struct | field | `vault_metadata` | `VaultMetadata` | 1941 | — | — |
| `WorkspaceWindow` struct | field | `editor` | `EditorViewState` | 1942 | — | — |
| `WorkspaceWindow` struct | field | `search` | `SearchState` | 1943 | — | — |
| `WorkspaceWindow` struct | field | `find` | `FindState` | 1944 | — | — |
| `WorkspaceWindow` struct | field | `find_worker` | `FindWorker` | 1945 | — | — |
| `WorkspaceWindow` struct | field | `events_tx` | `Sender<AppEvent>` | 1946 | — | — |
| `WorkspaceWindow` struct | field | `events_rx` | `Receiver<AppEvent>` | 1947 | — | — |
| `WorkspaceWindow` struct | field | `index_writer` | `IndexWriter` | 1948 | — | — |
| `WorkspaceWindow` struct | field | `search_worker` | `SearchWorker` | 1949 | — | — |
| `WorkspaceWindow` struct | field | `search_highlight_worker` | `SearchHighlightWorker` | 1950 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_worker` | `SpellcheckWorker` | 1951 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_requested` | `Option<(DocumentId, Revision)>` | 1952 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_document` | `Option<DocumentId>` | 1953 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_revision` | `Option<Revision>` | 1954 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_ranges` | `Arc<[Range<SourceOffset>]>` | 1955 | — | — |
| `WorkspaceWindow` struct | field | `spellcheck_suggestions` | `HashMap<String, Arc<[String]>>` | 1956 | — | The corrections for the words the last completed spell-check pass flagged, keyed by the w… |
| `WorkspaceWindow` struct | field | `spellcheck_last_error` | `Option<String>` | 1971 | — | — |
| `WorkspaceWindow` struct | field | `spell_suggestion_pending` | `Option<PendingSpellSuggestion>` | 1972 | — | — |
| `WorkspaceWindow` struct | field | `spell_suggestion_menu` | `Option<SpellSuggestionMenu>` | 1973 | — | — |
| `WorkspaceWindow` struct | field | `save_worker` | `SaveWorker` | 1974 | — | — |
| `WorkspaceWindow` struct | field | `git_worker` | `GitWorker` | 1975 | — | — |
| `WorkspaceWindow` struct | field | `git` | `GitUiState` | 1976 | — | — |
| `WorkspaceWindow` struct | field | `minimap_worker` | `MinimapWorker` | 1977 | — | — |
| `WorkspaceWindow` struct | field | `inline_image_worker` | `InlineImageWorker` | 1978 | — | — |
| `WorkspaceWindow` struct | field | `inline_image_cache` | `Rc<RefCell<InlineImageCache>>` | 1979 | — | — |
| `WorkspaceWindow` struct | field | `plugin_catalog` | `PluginCatalog` | 1980 | — | — |
| `WorkspaceWindow` struct | field | `plugin_worker` | `PluginWorker` | 1981 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud` | `ReadAloudState` | 1982 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_worker` | `ReadAloudWorker` | 1983 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recorder` | `ReadAloudRecorder` | 1984 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recording` | `RecordingState` | 1985 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_recording_name` | `Option<String>` | 1986 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_render_queue` | `VecDeque<QueuedTtsRender>` | 1987 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_backend` | `SpeechBackend` | 1988 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_panel_open` | `bool` | 1989 | — | Central floating Read Aloud launch/control palette opened from the activity rail. |
| `WorkspaceWindow` struct | field | `read_aloud_panel_was_open` | `bool` | 1991 | — | Remembered Read Aloud palette visibility across an editor-fullscreen period. Focus mode is |
| `WorkspaceWindow` struct | field | `read_aloud_follow_caret` | `Option<SourceOffset>` | 1996 | — | The caret offset Read Aloud follow last placed, while it owns the caret. The pump compares |
| `WorkspaceWindow` struct | field | `read_aloud_chunk_started_at` | `Option<Instant>` | 1999 | — | When the currently audible chunk started, and which chunk it was. Together with the chunk… |
| `WorkspaceWindow` struct | field | `read_aloud_started_index` | `Option<usize>` | 2008 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_chunk_elapsed` | `Duration` | 2009 | — | Audible time already accumulated inside the current chunk, i.e. the position the audio wi… |
| `WorkspaceWindow` struct | field | `read_aloud_pause_started_at` | `Option<Instant>` | 2012 | — | `Some` exactly while the session is paused, so the running anchor is known to be stopped. |
| `WorkspaceWindow` struct | field | `read_aloud_offset` | `Option<(DocumentId, Revision, SourceOffset)>` | 2014 | — | Cached estimate of the source offset Read Aloud is speaking right now, with the document… |
| `WorkspaceWindow` struct | field | `read_aloud_settings_open` | `bool` | 2022 | — | Detailed provider/chunk/buffer settings shown in the ordinary left sidebar. |
| `WorkspaceWindow` struct | field | `sidebar_panel_mode` | `SidebarPanelMode` | 2024 | — | — |
| `WorkspaceWindow` struct | field | `pending_tts_consent` | `Option<PendingTtsConsent>` | 2025 | — | — |
| `WorkspaceWindow` struct | field | `pending_read_aloud_document_change` | `Option<PendingReadAloudDocumentChange>` | 2026 | — | — |
| `WorkspaceWindow` struct | field | `read_aloud_accepted_stale_revision` | `Option<(DocumentId, Revision)>` | 2027 | — | — |
| `WorkspaceWindow` struct | field | `plugin_request_generation` | `u64` | 2028 | — | — |
| `WorkspaceWindow` struct | field | `plugin_in_flight` | `Option<u64>` | 2029 | — | — |
| `WorkspaceWindow` struct | field | `plugin_preview_build_in_flight` | `Option<u64>` | 2030 | — | — |
| `WorkspaceWindow` struct | field | `plugin_fault_counts` | `HashMap<String, u8>` | 2031 | — | — |
| `WorkspaceWindow` struct | field | `plugin_session_blocked` | `HashSet<String>` | 2032 | — | — |
| `WorkspaceWindow` struct | field | `plugin_command_picker` | `Option<PluginCommandPicker>` | 2033 | — | — |
| `WorkspaceWindow` struct | field | `pending_transform_preview` | `Option<PendingTransformPreview>` | 2034 | — | — |
| `WorkspaceWindow` struct | field | `transform_diff_list` | `ListState` | 2035 | — | — |
| `WorkspaceWindow` struct | field | `minimap_generation` | `u64` | 2036 | — | — |
| `WorkspaceWindow` struct | field | `minimap_observed_signature` | `Option<(DocumentId, Revision, usize)>` | 2037 | — | — |
| `WorkspaceWindow` struct | field | `minimap_dispatched_signature` | `Option<(DocumentId, Revision, usize)>` | 2038 | — | — |
| `WorkspaceWindow` struct | field | `minimap_dispatch_due` | `Option<Instant>` | 2039 | — | — |
| `WorkspaceWindow` struct | field | `minimap_snapshot` | `Option<Arc<MinimapSnapshot>>` | 2040 | — | — |
| `WorkspaceWindow` struct | field | `minimap_texture_cache` | `Rc<RefCell<crate::ui::minimap::MinimapTextureCache>>` | 2041 | — | — |
| `WorkspaceWindow` struct | field | `minimap_interaction_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2042 | — | Exact painted hit surface. Minimap gestures must not borrow editor-list bounds because the |
| `WorkspaceWindow` struct | field | `inline_title_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2045 | — | Exact painted width of the virtual filename row. The inline title reuses the file-tree |
| `WorkspaceWindow` struct | field | `rename_lane_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2051 | — | Exact painted width of the rename lane in whichever file list is on screen. |
| `WorkspaceWindow` struct | field | `minimap_pointer_gesture` | `Option<MinimapPointerGesture>` | 2060 | — | — |
| `WorkspaceWindow` struct | field | `minimap_scroll_generation` | `u64` | 2061 | — | — |
| `WorkspaceWindow` struct | field | `font_catalog` | `FontCatalogWorker` | 2062 | — | — |
| `WorkspaceWindow` struct | field | `font_catalog_loading` | `bool` | 2063 | — | — |
| `WorkspaceWindow` struct | field | `focus_handle` | `FocusHandle` | 2064 | — | — |
| `WorkspaceWindow` struct | field | `tree_list` | `ListState` | 2065 | — | — |
| `WorkspaceWindow` struct | field | `tree_list_ids` | `Vec<FileId>` | 2066 | — | — |
| `WorkspaceWindow` struct | field | `tree_projection_cache` | `Option<TreeProjectionCache>` | 2067 | — | — |
| `WorkspaceWindow` struct | field | `tree_expanded_epoch` | `u64` | 2068 | — | — |
| `WorkspaceWindow` struct | field | `tree_manual_epoch` | `u64` | 2069 | — | — |
| `WorkspaceWindow` struct | field | `flat_manual_epoch` | `u64` | 2070 | — | — |
| `WorkspaceWindow` struct | field | `flat_list` | `ListState` | 2071 | — | — |
| `WorkspaceWindow` struct | field | `flat_list_ids` | `Vec<FileId>` | 2072 | — | — |
| `WorkspaceWindow` struct | field | `flat_preview_cache` | `Rc<RefCell<HashMap<VaultRelativePath, FlatPreviewEntry>>>` | 2073 | — | Cached one-line text previews for the two-line flat list, keyed by relative path. |
| `WorkspaceWindow` struct | field | `flat_preview_in_flight` | `HashSet<VaultRelativePath>` | 2080 | — | The paths whose preview read is currently in flight. |
| `WorkspaceWindow` struct | field | `search_results_list` | `ListState` | 2087 | — | Virtual list backing the sidebar search results. A 500-hit search must not materialize 500 |
| `WorkspaceWindow` struct | field | `search_results_revealed` | `Option<(u64, usize)>` | 2091 | — | The `(result epoch, search.selected)` pair the results list was last scrolled for. Keying… |
| `WorkspaceWindow` struct | field | `pending_sidebar_reveal` | `Option<FileId>` | 2095 | — | — |
| `WorkspaceWindow` struct | field | `pending_sidebar_reveal_center` | `bool` | 2096 | — | — |
| `WorkspaceWindow` struct | field | `deferred_session_dirty` | `bool` | 2097 | — | A session capture+persist a sidebar scroll handler asked for but may not perform itself. |
| `WorkspaceWindow` struct | field | `pending_replace_undo_reveal` | `Option<ReplaceUndoReveal>` | 2105 | — | Where a single find-bar replacement wrote; consumed by the next Undo (see [`ReplaceUndoRe… |
| `WorkspaceWindow` struct | field | `pending_tree_scroll_restore` | `Option<VaultRelativePath>` | 2107 | — | — |
| `WorkspaceWindow` struct | field | `pending_flat_scroll_restore` | `Option<VaultRelativePath>` | 2108 | — | — |
| `WorkspaceWindow` struct | field | `last_sidebar_view_state_capture` | `Option<Instant>` | 2109 | — | — |
| `WorkspaceWindow` struct | field | `index_health_in_flight` | `bool` | 2110 | — | — |
| `WorkspaceWindow` struct | field | `index_health_due` | `Option<Instant>` | 2111 | — | — |
| `WorkspaceWindow` struct | field | `tree_drag` | `Option<TreeDragState>` | 2112 | — | — |
| `WorkspaceWindow` struct | field | `activity_rail_drag` | `Option<ActivityRailDragState>` | 2113 | — | — |
| `WorkspaceWindow` struct | field | `editor_surface` | `Entity<EditorSurface>` | 2114 | — | — |
| `WorkspaceWindow` struct | field | `editor_list` | `ListState` | 2115 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_document` | `Option<DocumentId>` | 2116 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_revision` | `Option<Revision>` | 2117 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_reveal_line` | `usize` | 2118 | — | — |
| `WorkspaceWindow` struct | field | `editor_list_reveal_spans` | `Vec<Range<SourceOffset>>` | 2119 | — | — |
| `WorkspaceWindow` struct | field | `editor_page_anchors` | `Vec<ListOffset>` | 2120 | — | The page positions a page turn has visited, oldest first. The last entry is where the rea… |
| `WorkspaceWindow` struct | field | `editor_page_turn` | `EditorPageTurn` | 2131 | — | Where the page turn in flight is in its life, or [`EditorPageTurn::Idle`]. |
| `WorkspaceWindow` struct | field | `editor_page_anchor_geometry` | `Option<(f32, f32, f32)>` | 2137 | — | The geometry the page history was built against: `(viewport width, viewport height, row |
| `WorkspaceWindow` struct | field | `vertical_caret_column` | `Option<usize>` | 2145 | — | — |
| `WorkspaceWindow` struct | field | `vertical_caret_x` | `Option<f32>` | 2146 | — | — |
| `WorkspaceWindow` struct | field | `caret_reveal_generation` | `u64` | 2147 | — | Cancels the narrow far-offscreen Enter viewport animation when manual navigation takes |
| `WorkspaceWindow` struct | field | `editor_block_layouts` | `Rc<RefCell<Vec<EditorBlockLayout>>>` | 2150 | — | — |
| `WorkspaceWindow` struct | field | `editor_pointer_rows` | `Rc<RefCell<Vec<EditorPointerRowLayout>>>` | 2151 | — | — |
| `WorkspaceWindow` struct | field | `editor_pointer_rows_offset` | `Rc<RefCell<Option<ListOffset>>>` | 2152 | — | Logical list offset at the moment `editor_pointer_rows` was captured. The rows are read o… |
| `WorkspaceWindow` struct | field | `spotlight_results_content_height` | `Rc<Cell<f32>>` | 2157 | — | Intrinsic height of the Spotlight result rows, in CSS pixels, captured from the previous |
| `WorkspaceWindow` struct | field | `ime_document` | `Option<DocumentId>` | 2160 | — | — |
| `WorkspaceWindow` struct | field | `ime_marked_range` | `Option<Range<SourceOffset>>` | 2161 | — | — |
| `WorkspaceWindow` struct | field | `search_input_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2162 | — | Geometry/drag authority for whichever one-line search field is currently active. Only one |
| `WorkspaceWindow` struct | field | `search_mouse_selection_anchor_utf16` | `Option<usize>` | 2165 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_filter` | `SidebarFilterState` | 2166 | — | The sidebar's name filter. See [`SidebarFilterState`]. |
| `WorkspaceWindow` struct | field | `outline_filter` | `SidebarFilterState` | 2168 | — | The right pane's heading filter, painted in place of the pane's header strip. |
| `WorkspaceWindow` struct | field | `filter_bounds` | `Rc<RefCell<[Option<Bounds<Pixels>>; 2]>>` | 2174 | — | Where each filter's text was painted, for point-to-offset mapping, indexed by |
| `WorkspaceWindow` struct | field | `filter_mouse_selection_anchor_utf16` | `[Option<usize>; 2]` | 2182 | — | The UTF-16 offset a filter's drag-selection is anchored at, while the button is held, |
| `WorkspaceWindow` struct | field | `pending_outline_center` | `bool` | 2185 | — | Set when the outline should centre itself on the heading the caret is in, consumed by |
| `WorkspaceWindow` struct | field | `outline_last_active_row` | `Option<usize>` | 2191 | — | The outline row the pane painted as active on the last frame, so "the active heading chan… |
| `WorkspaceWindow` struct | field | `code_copied` | `Option<CodeCopyConfirmation>` | 2197 | — | The code block whose copy control is showing `COPIED`, if any. |
| `WorkspaceWindow` struct | field | `code_copy_token` | `u64` | 2203 | — | Monotone source of [`CodeCopyConfirmation::token`]. |
| `WorkspaceWindow` struct | field | `find_input_bounds` | `Rc<RefCell<[Option<Bounds<Pixels>>; 2]>>` | 2205 | — | Hit-test geometry for the find bar's two one-line fields, indexed by `find_field_slot`. |
| `WorkspaceWindow` struct | field | `find_mouse_selection_anchor` | `Option<usize>` | 2210 | — | The fixed end of a find-field drag-selection, in bytes into the focused field. |
| `WorkspaceWindow` struct | field | `git_history_list` | `ListState` | 2212 | — | — |
| `WorkspaceWindow` struct | field | `git_changes_list` | `ListState` | 2213 | — | — |
| `WorkspaceWindow` struct | field | `caret_visible` | `bool` | 2214 | — | — |
| `WorkspaceWindow` struct | field | `next_caret_toggle` | `Instant` | 2215 | — | — |
| `WorkspaceWindow` struct | field | `rename_edit` | `Option<RenameEdit>` | 2216 | — | — |
| `WorkspaceWindow` struct | field | `expected_self_rename` | `Option<ExpectedSelfRename>` | 2217 | — | — |
| `WorkspaceWindow` struct | field | `pending_rename_preview` | `Option<PendingRenamePreview>` | 2218 | — | — |
| `WorkspaceWindow` struct | field | `pending_git_rename` | `Option<PendingGitRenameDecision>` | 2219 | — | — |
| `WorkspaceWindow` struct | field | `git_rename_in_flight` | `Option<GitRenameInFlight>` | 2220 | — | — |
| `WorkspaceWindow` struct | field | `mouse_selection_anchor` | `Option<SourceOffset>` | 2221 | — | — |
| `WorkspaceWindow` struct | field | `editor_drag_autoscroll` | `Option<EditorDragAutoscroll>` | 2222 | — | Active drag-selection edge autoscroll, if the pointer is holding at an editor viewport ed… |
| `WorkspaceWindow` struct | field | `editor_drag_autoscroll_generation` | `u64` | 2225 | — | — |
| `WorkspaceWindow` struct | field | `context_menu` | `Option<ContextMenuState>` | 2226 | — | — |
| `WorkspaceWindow` struct | field | `media_session` | `MediaSession` | 2227 | — | The host-owned OS media session, and the transport commands it delivers. |
| `WorkspaceWindow` struct | field | `media_session_events` | `Receiver<MediaSessionEvent>` | 2234 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_generation` | `u64` | 2235 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_pending_key` | `Option<String>` | 2236 | — | — |
| `WorkspaceWindow` struct | field | `file_tooltip_pending_preview` | `Option<(u64, FileTooltipPreview)>` | 2237 | — | Excerpt for a tooltip whose hover delay has not elapsed yet. |
| `WorkspaceWindow` struct | field | `file_tooltip_overlay` | `Option<FileTooltipOverlay>` | 2244 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_open` | `bool` | 2245 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_query` | `String` | 2246 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_selection_utf16` | `Range<usize>` | 2247 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_selection_reversed` | `bool` | 2248 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_marked_range_utf16` | `Option<Range<usize>>` | 2249 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_focused` | `bool` | 2250 | — | — |
| `WorkspaceWindow` struct | field | `vault_switcher_input_bounds` | `Rc<RefCell<Option<Bounds<Pixels>>>>` | 2251 | — | — |
| `WorkspaceWindow` struct | field | `activity_rail_plugin_overflow_open` | `bool` | 2252 | — | True while the rail's plugin-overflow popup is open. |
| `WorkspaceWindow` struct | field | `settings_open` | `bool` | 2259 | — | — |
| `WorkspaceWindow` struct | field | `settings_section` | `SettingsSection` | 2260 | — | — |
| `WorkspaceWindow` struct | field | `font_picker` | `Option<FontSettingTarget>` | 2261 | — | — |
| `WorkspaceWindow` struct | field | `available_fonts` | `Vec<String>` | 2262 | — | — |
| `WorkspaceWindow` struct | field | `font_picker_list` | `ListState` | 2263 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_resize_active` | `bool` | 2264 | — | — |
| `WorkspaceWindow` struct | field | `sidebar_resize_hovered` | `bool` | 2265 | — | True while the pointer is inside the sidebar resize grab band. Tracked separately from |
| `WorkspaceWindow` struct | field | `right_pane_resize_active` | `bool` | 2269 | — | True while the right pane's resize band owns the pointer gesture. |
| `WorkspaceWindow` struct | field | `right_pane_resize_hovered` | `bool` | 2271 | — | See `sidebar_resize_hovered`: the resize cursor must appear on hover as well as mid-drag,… |
| `WorkspaceWindow` struct | field | `right_pane_resize_origin` | `Option<(f32, f32)>` | 2274 | — | `(pointer_x, width)` in logical pixels, captured when the pane drag started. |
| `WorkspaceWindow` struct | field | `outline_list` | `ListState` | 2280 | — | Virtual list backing the right pane's outline. |
| `WorkspaceWindow` struct | field | `outline_list_offsets` | `Vec<usize>` | 2286 | — | Heading offsets currently spliced into `outline_list`, so a re-render can splice only the |
| `WorkspaceWindow` struct | field | `scrollbar_drag` | `Option<ScrollbarDrag>` | 2289 | — | — |
| `WorkspaceWindow` struct | field | `scroll_to_top_generation` | `u64` | 2290 | — | — |
| `WorkspaceWindow` struct | field | `editor_scroll_tween_generation` | `u64` | 2291 | — | Supersedes an in-flight editor scroll tween. |
| `WorkspaceWindow` struct | field | `editor_scroll_tween_request` | `Option<EditorScrollRequest>` | 2297 | — | A source line the next `tick` should animate to, and whether it belongs in the middle of… |
| `WorkspaceWindow` struct | field | `pending_tab_close` | `HashMap<DocumentId, Vec<TabId>>` | 2304 | — | — |
| `WorkspaceWindow` struct | field | `pending_file_operation` | `Option<PendingFileOperation>` | 2305 | — | — |
| `WorkspaceWindow` struct | field | `pending_vault_switch` | `Option<PendingVaultSwitch>` | 2306 | — | — |
| `WorkspaceWindow` struct | field | `external_workspace` | `Option<ExternalWorkspaceSession>` | 2307 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_exports` | `HashSet<DocumentId>` | 2308 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_save_targets` | `HashMap<DocumentId, std::path::PathBuf>` | 2309 | — | — |
| `WorkspaceWindow` struct | field | `external_close_prompt` | `Option<ExternalClosePrompt>` | 2310 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_remove_after_save` | `HashMap<DocumentId, VaultRelativePath>` | 2311 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_discard_after_save` | `HashMap<DocumentId, VaultRelativePath>` | 2312 | — | — |
| `WorkspaceWindow` struct | field | `pending_external_remove_after_export` | `Option<VaultRelativePath>` | 2313 | — | — |
| `WorkspaceWindow` struct | field | `external_existence_checked_at` | `Option<Instant>` | 2314 | — | When the mirror statuses were last re-checked for *existence* only. The check is a `stat`… |
| `WorkspaceWindow` struct | field | `session_dirty_since` | `Option<Instant>` | 2318 | — | — |
| `WorkspaceWindow` struct | field | `last_live_view_state_capture` | `Option<Instant>` | 2319 | — | — |
| `WorkspaceWindow` struct | field | `last_persisted_session` | `VaultSession` | 2320 | — | — |
| `WorkspaceWindow` struct | field | `session_write_thread` | `Option<thread::JoinHandle<(VaultSession, Result<(), String>)>>` | 2321 | — | — |
| `WorkspaceWindow` struct | field | `decorations_dirty_since` | `Option<Instant>` | 2322 | — | — |
| `WorkspaceWindow` struct | field | `last_persisted_decorations` | `VaultDecorations` | 2323 | — | — |
| `WorkspaceWindow` struct | field | `decorations_write_thread` | `Option<thread::JoinHandle<(VaultDecorations, Result<(), String>)>>` | 2324 | — | — |
| `WorkspaceWindow` struct | field | `_theme_appearance_subscription` | `gpui::Subscription` | 2325 | — | — |
| `WorkspaceWindow` struct | field | `_window_activation_subscription` | `gpui::Subscription` | 2326 | — | Re-checks the open document against disk whenever this window becomes active. The vault |
| `LinkDestination` enum | variant | `External` | `(String)` | 2337 | — | A destination the operating system's link handler opens. |
| `LinkDestination` enum | variant | `Vault` | `(VaultRelativePath, String)` | 2339 | — | A vault note, resolved against the tree the way a wikilink is. |
| `RenameWordClass` enum | variant | `Word` | — | 25183 | — | — |
| `RenameWordClass` enum | variant | `Space` | — | 25184 | — | — |
| `RenameWordClass` enum | variant | `Punctuation` | — | 25185 | — | — |
| `EditorScrollbarFrameUnits` struct | field | `total_units` | `f32` | 25201 | — | Whole-document source-line units, from the stable source-unit estimate. |
| `EditorScrollbarFrameUnits` struct | field | `visible_units` | `f32` | 25203 | — | Visible source-line units, always from the stable estimate — see `editor_scrollbar_frame_… |
| `EditorScrollbarFrameUnits` struct | field | `top_units` | `f32` | 25205 | — | Source-line position of the viewport top, from the measured rows when a capture exists. |
| `EditorScrollbarFrameUnits` struct | field | `at_real_bottom` | `bool` | 25207 | — | Whether the document end is genuinely on screen in this frame. |
| `EditorPositionAuthority` enum | variant | `Measured` | — | 25218 | — | The measured rows captured by the previous completed prepaint. |
| `EditorPositionAuthority` enum | variant | `Stable` | — | 25224 | — | The stable source-unit estimate, i.e. the position the app itself last named. |

<a id="f0-mods"></a>

### Modules

#### `caption` — lines 304–304 · 1 lines · 0 items

_No items._

#### `chrome_helpers` — lines 365–365 · 1 lines · 0 items

_No items._

#### `search_helpers` — lines 615–615 · 1 lines · 0 items

_No items._

#### `editor_page_math` — lines 618–618 · 1 lines · 0 items

_No items._

#### `fmt` — lines 649–649 · 1 lines · 0 items

_No items._

#### `external_flat` — lines 652–652 · 1 lines · 0 items

_No items._

#### `text_measure` — lines 669–669 · 1 lines · 0 items

_No items._

#### `landing` — lines 672–672 · 1 lines · 0 items

_No items._

#### `overlays` — lines 744–744 · 1 lines · 0 items

_No items._

#### `settings` — lines 842–842 · 1 lines · 0 items

_No items._

#### `editor_shaping` — lines 1258–1258 · 1 lines · 0 items

_No items._

#### `plugins` — lines 2343–2343 · 1 lines · 0 items

_No items._

#### `git` — lines 2345–2345 · 1 lines · 0 items

_No items._

#### `read_aloud` — lines 2347–2347 · 1 lines · 0 items

_No items._

#### `table_layout` — lines 24155–24155 · 1 lines · 0 items

_No items._

#### `editor_render` — lines 24158–24158 · 1 lines · 0 items

_No items._

#### `find_helpers` — lines 25169–25169 · 1 lines · 0 items

_No items._

#### `editor_pointer` — lines 25172–25172 · 1 lines · 0 items

_No items._

#### `text_utf16` — lines 25175–25175 · 1 lines · 0 items

_No items._

#### `rename_helpers` — lines 25178–25178 · 1 lines · 0 items

_No items._

#### `editor_scroll` — lines 25188–25188 · 1 lines · 0 items

_No items._

#### `ui_scale` — lines 25191–25191 · 1 lines · 0 items

_No items._

#### `read_aloud_helpers` — lines 25194–25194 · 1 lines · 0 items

_No items._

#### `lifecycle_helpers` — lines 25235–25235 · 1 lines · 0 items

_No items._

#### `vault_paths` — lines 25238–25238 · 1 lines · 0 items

_No items._

#### `tests` (test module) — lines 25241–25242 · 2 lines · 0 items

cfg(test)

_No items._

#### `iteration33_table_layout_tests` (test module) — lines 25244–25245 · 2 lines · 0 items

cfg(test)

_No items._

#### `iteration27_rename_tests` (test module) — lines 25247–25248 · 2 lines · 0 items

cfg(test)

_No items._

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
| 307–307 | — | const | `TABBAR_HEIGHT` | `const TABBAR_HEIGHT: f32` | — |
| 309–314 | — | const | `STATUS_BAR_HEIGHT` | `const STATUS_BAR_HEIGHT: f32` | Height of the full-width bottom bar that carries the mode rail and the file readouts. |
| 316–321 | — | const | `RAIL_BUTTON_SIZE` | `const RAIL_BUTTON_SIZE: f32` | The mode rail is horizontal, inside the bottom bar: one row of controls reading left to r… |
| 322–322 | — | const | `RAIL_ICON_SIZE` | `const RAIL_ICON_SIZE: f32` | — |
| 323–323 | — | const | `RAIL_ITEM_GAP` | `const RAIL_ITEM_GAP: f32` | — |
| 324–324 | — | const | `RAIL_HORIZONTAL_PADDING` | `const RAIL_HORIZONTAL_PADDING: f32` | — |
| 326–331 | — | const | `RAIL_SECTION_DIVIDER_WIDTH` | `const RAIL_SECTION_DIVIDER_WIDTH: f32` | The rule between the system modes and the plugin commands. |
| 332–332 | — | const | `RAIL_SECTION_DIVIDER_HEIGHT` | `const RAIL_SECTION_DIVIDER_HEIGHT: f32` | — |
| 333–333 | — | const | `RAIL_SECTION_DIVIDER_ALPHA` | `const RAIL_SECTION_DIVIDER_ALPHA: f32` | — |
| 335–348 | — | const | `MAX_ACTIVITY_RAIL_PLUGIN_MODES` | `const MAX_ACTIVITY_RAIL_PLUGIN_MODES: usize` | How many plugin-contributed mode entries the rail will carry, and how many of them sit in… |
| 349–349 | — | const | `ACTIVITY_RAIL_INLINE_PLUGIN_MODES` | `const ACTIVITY_RAIL_INLINE_PLUGIN_MODES: usize` | — |
| 351–356 | — | const | `ACTIVITY_RAIL_OVERFLOW_COLUMNS` | `const ACTIVITY_RAIL_OVERFLOW_COLUMNS: usize` | How many overflow entries share a row in the rail's overflow popup. |
| 358–363 | — | type alias | `ActivityRailPluginEntry` | `type ActivityRailPluginEntry = (String, String, String)` | One plugin-contributed rail entry: `(persisted key, plugin id, command id)`. |
| 368–373 | — | const | `TOP_CHROME_COLLAPSED_WIDTH` | `const TOP_CHROME_COLLAPSED_WIDTH: f32` | Width of the topbar's left chrome while the sidebar is collapsed. |
| 375–381 | — | const | `SEARCH_MIN_INDEXED_QUERY_CHARS` | `const SEARCH_MIN_INDEXED_QUERY_CHARS: usize` | The shortest query the indexed search is asked to answer. |
| 382–382 | — | const | `GIT_HISTORY_POPUP_GAP` | `const GIT_HISTORY_POPUP_GAP: f32` | — |
| 383–383 | — | const | `EDITOR_SCROLL_FALLBACK_ROW_HEIGHT` | `const EDITOR_SCROLL_FALLBACK_ROW_HEIGHT: f32` | — |
| 388–388 | — | const | `EDITOR_DRAG_AUTOSCROLL_BAND` | `const EDITOR_DRAG_AUTOSCROLL_BAND: f32` | — |
| 389–389 | — | const | `EDITOR_DRAG_AUTOSCROLL_MAX_STEP` | `const EDITOR_DRAG_AUTOSCROLL_MAX_STEP: f32` | — |
| 390–390 | — | const | `EDITOR_DRAG_AUTOSCROLL_TICK` | `const EDITOR_DRAG_AUTOSCROLL_TICK: Duration` | — |
| 394–394 | — | const | `EDITOR_LIST_OVERDRAW_PX` | `const EDITOR_LIST_OVERDRAW_PX: f32` | — |
| 398–398 | — | const | `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | `const EDITOR_PREPARED_BLOCK_CACHE_LIMIT: usize` | — |
| 399–399 | — | const | `EDITOR_SHAPED_LINE_CACHE_LIMIT` | `const EDITOR_SHAPED_LINE_CACHE_LIMIT: usize` | — |
| 400–400 | — | const | `EDITOR_NUMBER_SHAPE_CACHE_LIMIT` | `const EDITOR_NUMBER_SHAPE_CACHE_LIMIT: usize` | — |
| 401–403 | — | const | `EDITOR_TABLE_METRICS_CACHE_LIMIT` | `const EDITOR_TABLE_METRICS_CACHE_LIMIT: usize` | How many tables keep their measured column widths between frames. Entries are tiny and a… |
| 404–405 | — | const | `TABLE_CELL_PADDING_X` | `const TABLE_CELL_PADDING_X: f32` | Horizontal padding inside a rendered table cell, in logical pixels at 100% zoom. |
| 406–407 | — | const | `TABLE_CELL_RULE_WIDTH` | `const TABLE_CELL_RULE_WIDTH: f32` | Width of the vertical rule drawn between two rendered table cells, in logical pixels. |
| 408–409 | — | const | `TABLE_ROW_EDGE_WIDTH` | `const TABLE_ROW_EDGE_WIDTH: f32` | Width of the border a table row draws along its own left and right edge, in logical pixel… |
| 410–410 | — | const | `TRANSFORM_PREVIEW_OVERDRAW_PX` | `const TRANSFORM_PREVIEW_OVERDRAW_PX: f32` | — |
| 411–411 | — | const | `GIT_STATUS_DELAY` | `const GIT_STATUS_DELAY: Duration` | — |
| 412–412 | — | const | `GIT_CHANGES_REFRESH_INTERVAL` | `const GIT_CHANGES_REFRESH_INTERVAL: Duration` | — |
| 413–413 | — | const | `GIT_HISTORY_LIMIT` | `const GIT_HISTORY_LIMIT: usize` | — |
| 414–414 | — | const | `MINIMAP_UPDATE_DELAY` | `const MINIMAP_UPDATE_DELAY: Duration` | — |
| 415–415 | — | const | `MINIMAP_RETRY_DELAY` | `const MINIMAP_RETRY_DELAY: Duration` | — |
| 416–416 | — | const | `MINIMAP_AUTO_LINE_THRESHOLD` | `const MINIMAP_AUTO_LINE_THRESHOLD: u32` | — |
| 417–417 | — | const | `MINIMAP_WHEEL_LINE_PX` | `const MINIMAP_WHEEL_LINE_PX: f32` | — |
| 418–418 | — | const | `MINIMAP_WHEEL_SCROLL_MULTIPLIER` | `const MINIMAP_WHEEL_SCROLL_MULTIPLIER: f32` | — |
| 419–419 | — | const | `MINIMAP_DRAG_THRESHOLD_PX` | `const MINIMAP_DRAG_THRESHOLD_PX: f32` | — |
| 420–420 | — | const | `SCROLL_TO_TOP_FRAMES` | `const SCROLL_TO_TOP_FRAMES: u8` | — |
| 421–421 | — | const | `SCROLL_TO_TOP_FRAME` | `const SCROLL_TO_TOP_FRAME: Duration` | — |
| 422–431 | — | const | `EDITOR_SCROLL_TWEEN_FRAMES` | `const EDITOR_SCROLL_TWEEN_FRAMES: u8` | An in-document scroll tween. Nine frames of 14 ms is about 126 ms: long enough that the e… |
| 432–432 | — | const | `EDITOR_SCROLL_TWEEN_FRAME` | `const EDITOR_SCROLL_TWEEN_FRAME: Duration` | — |
| 433–447 | — | const | `PAGE_SCROLL_OVERLAP_LINES` | `const PAGE_SCROLL_OVERLAP_LINES: f32` | How much of the previous screen a page turn leaves behind, in **lines of body text**. |
| 448–450 | — | const | `PAGE_SCROLL_HISTORY_LIMIT` | `const PAGE_SCROLL_HISTORY_LIMIT: usize` | How many page positions the history keeps. A reader walks forward and back over a handful… |
| 451–451 | — | const | `BASE_REM_SIZE` | `const BASE_REM_SIZE: f32` | — |
| 452–452 | — | const | `UI_ZOOM_STEP` | `const UI_ZOOM_STEP: f32` | — |
| 453–454 | — | const | `EDITOR_FONT_SIZE_STEP` | `const EDITOR_FONT_SIZE_STEP: f32` | One press of `Cmd+=` / `Cmd+-` while the note text owns the keyboard. |
| 455–457 | — | const | `EDITOR_FONT_SIZE_MIN` | `const EDITOR_FONT_SIZE_MIN: f32` | Bounds shared with the Settings window's editor-font control so the shortcut and the cont… |
| 458–458 | — | const | `EDITOR_FONT_SIZE_MAX` | `const EDITOR_FONT_SIZE_MAX: f32` | — |
| 459–461 | — | const | `FIND_FIELD_FONT_BASE` | `const FIND_FIELD_FONT_BASE: f32` | Base point size of the find bar's one-line fields. Shared by the renderer and the pointer… |
| 463–469 | — | const | `FIND_BAR_STANDARD_WIDTH` | `const FIND_BAR_STANDARD_WIDTH: f32` | The find bar's width when it is not spanning the editor. |
| 470–474 | — | const | `FIND_BAR_MIN_WIDTH` | `const FIND_BAR_MIN_WIDTH: f32` | The narrowest the bar may become. In full width it spans the editor, and on a narrow wind… |
| 475–476 | — | const | `FIND_BAR_EDGE_INSET` | `const FIND_BAR_EDGE_INSET: f32` | How far the full-width bar is inset from the editor's left edge. |
| 477–484 | — | const | `FIND_BAR_WIDEN_STRIP_WIDTH` | `const FIND_BAR_WIDEN_STRIP_WIDTH: f32` | The narrow vertical strip on the bar's left edge that switches its width. |
| 485–489 | — | const | `FIND_BAR_CONTROL_SIZE` | `const FIND_BAR_CONTROL_SIZE: f32` | Size of a square control in the bar's trailing action cluster. |
| 490–491 | — | const | `FIND_BAR_OPTION_SIZE` | `const FIND_BAR_OPTION_SIZE: f32` | Size of an option toggle (`Aa` / `W` / `.*`). |
| 492–498 | — | const | `FIND_BAR_OPTIONS_WIDTH` | `const FIND_BAR_OPTIONS_WIDTH: f32` | The width of the option column. |
| 499–500 | — | const | `FIND_BAR_GAP` | `const FIND_BAR_GAP: f32` | The bar's gap, used both between and inside its rows. |
| 501–503 | — | const | `FIND_BAR_OPTION_GAP` | `const FIND_BAR_OPTION_GAP: f32` | The tighter gap *inside* the option group, so `Aa W .*` reads as one cluster sitting left… |
| 504–508 | — | const | `FIND_BAR_ACTION_WIDTH` | `const FIND_BAR_ACTION_WIDTH: f32` | The width shared by the two text actions (`Find`, `Replace`). |
| 509–510 | — | const | `FIND_BAR_FIELD_COLUMN` | `const FIND_BAR_FIELD_COLUMN: usize` | Which entry of [`FIND_BAR_COLUMNS`] is the flexible text field. |
| 511–533 | — | const | `FIND_BAR_COLUMNS` | `const FIND_BAR_COLUMNS: [f32; 7]` | The find bar's column template, shared by the query row and the replace row. |
| 535–540 | — | const | `FIND_BAR_ALL_WIDTH` | `const FIND_BAR_ALL_WIDTH: f32` | The width of `All`, which spans the query row's last two columns including the gap betwee… |
| 542–547 | — | const | `_` | `const _: ()` | The template's one flexible column has to be the field's. |
| 549–550 | — | const | `FIND_EVENT_TTL` | `const FIND_EVENT_TTL: Duration` | How long a find-local event message replaces the counter before the counter comes back. |
| 552–557 | — | const | `FIND_EVENT_FADE` | `const FIND_EVENT_FADE: Duration` | How long the cross-fade between the counter and an event message takes. |
| 559–564 | — | const | `FIND_COUNT_ALPHA` | `const FIND_COUNT_ALPHA: f32` | The counter block's text alphas. |
| 565–565 | — | const | `FIND_COUNT_EMPTY_ALPHA` | `const FIND_COUNT_EMPTY_ALPHA: f32` | — |
| 566–566 | — | const | `FIND_EVENT_ALPHA` | `const FIND_EVENT_ALPHA: f32` | — |
| 568–575 | — | const | `FIND_REGEX_METACHARACTERS` | `const FIND_REGEX_METACHARACTERS: &[char]` | The characters a regex reads as syntax rather than as text to search for. |
| 577–582 | — | const | `FIND_END_OF_MATCHES_NOTICE` | `const FIND_END_OF_MATCHES_NOTICE: &str` | Shown when a stepper runs into the end of the match set. |
| 583–583 | — | const | `FIND_START_OF_MATCHES_NOTICE` | `const FIND_START_OF_MATCHES_NOTICE: &str` | — |
| 584–590 | — | const | `FIND_COUNT_PENDING_LABEL` | `const FIND_COUNT_PENDING_LABEL: &str` | The counter's reading while the match set does not belong to the note's current revision. |
| 591–593 | — | const | `FIND_NO_MORE_BELOW` | `const FIND_NO_MORE_BELOW: &str` | The same edge, appended to a replacement that did happen. Lower case, because it is the s… |
| 594–594 | — | const | `FIND_NO_MORE_ABOVE` | `const FIND_NO_MORE_ABOVE: &str` | — |
| 596–600 | — | const | `FIND_MATCH_OUTLINE_WIDTH` | `const FIND_MATCH_OUTLINE_WIDTH: f32` | The stroke around a find-bar match in the editor. |
| 601–606 | — | const | `FIND_MATCH_CORNER_RADIUS` | `const FIND_MATCH_CORNER_RADIUS: f32` | The corner radius of a match outline. |
| 608–613 | — | const | `TOOLTIP_PREVIEW_LINE_CHARS` | `const TOOLTIP_PREVIEW_LINE_CHARS: usize` | Characters of a tooltip preview that are assumed to fit on one wrapped line. |
| 621–627 | — | const | `SPINNER_GLYPH_STEP` | `const SPINNER_GLYPH_STEP: Duration` | How long one glyph of the shared `◐◓◑◒` busy indicator stays on screen. |
| 629–637 | — | const | `TREE_LABEL_OPTIONS` | `const TREE_LABEL_OPTIONS: [TreeLabelColor; 7]` | — |
| 639–646 | — | const | `TAB_LABEL_TINT_ALPHA` | `const TAB_LABEL_TINT_ALPHA: f32` | How strongly a tab's colour label tints its ground. |
| 647–647 | — | const | `TAB_LABEL_TINT_ALPHA_ACTIVE` | `const TAB_LABEL_TINT_ALPHA_ACTIVE: f32` | — |
| 926–933 | — | type alias | `SidebarFilterState` | `type SidebarFilterState = FilterField` | The sidebar's name filter and the right pane's heading filter. |
| 1911–1912 | — | const | `CODE_COPY_CONFIRMATION_TTL` | `const CODE_COPY_CONFIRMATION_TTL: Duration` | How long a code block's copy control reads `COPIED` before it goes back to `COPY`. |
| 1914–1919 | — | const | `CODE_COPY_CONTROL_MIN_WIDTH` | `const CODE_COPY_CONTROL_MIN_WIDTH: f32` | The copy control's width, sized for the longer of its two labels. |

<a id="f0-tests"></a>

### Tests

0 test item(s) over 0 lines (0.0%) in 3 test module(s).

| Test module | Lines | Len | Tests | Items |
| --- | --- | ---: | ---: | ---: |
| `tests` | 25241–25242 | 2 | 0 | 0 |
| `iteration33_table_layout_tests` | 25244–25245 | 2 | 0 | 0 |
| `iteration27_rename_tests` | 25247–25248 | 2 | 0 | 0 |

_None._

<a id="f0-metrics"></a>

### Function metrics

**Longest functions** — extraction candidates

| Lines | Len | Vis | Recv | Br | Dep | Name | Parent |
| --- | ---: | --- | --- | ---: | ---: | --- | --- |
| 24162–24925 | 764 | — | &mut self | 31 | 7 | `render` | `impl Render for EditorSurface` |
| 22655–23386 | 732 | — | &mut self | 17 | 5 | `render_settings_content` | `impl WorkspaceWindow` |
| 15868–16390 | 523 | — | &mut self | 28 | 11 | `render_tree` | `impl WorkspaceWindow` |
| 16392–16886 | 495 | — | &mut self | 18 | 10 | `render_flat_files` | `impl WorkspaceWindow` |
| 21567–22049 | 483 | — | &mut self | 41 | 7 | `render_spotlight` | `impl WorkspaceWindow` |
| 20602–21073 | 472 | — | &mut self | 19 | 4 | `render_find_in_file` | `impl WorkspaceWindow` |
| 3371–3825 | 455 | — | &mut self | 58 | 7 | `apply_event` | `impl WorkspaceWindow` |
| 18695–19131 | 437 | — | &mut self | 11 | 8 | `render_global_search` | `impl WorkspaceWindow` |
| 2350–2745 | 396 | pub | — | 16 | 7 | `new` | `impl WorkspaceWindow` |
| 2747–3066 | 320 | — | &mut self | 44 | 4 | `tick` | `impl WorkspaceWindow` |
| 5245–5556 | 312 | — | &mut self | 53 | 5 | `on_key_down` | `impl WorkspaceWindow` |
| 11715–11993 | 279 | — | &mut self | 31 | 8 | `apply_save_result` | `impl WorkspaceWindow` |
| 24929–25166 | 238 | — | &mut self | 5 | 3 | `render` | `impl Render for WorkspaceWindow` |
| 4377–4605 | 229 | — | &mut self | 20 | 8 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 19406–19630 | 225 | — | &mut self | 10 | 10 | `render_tabbar` | `impl WorkspaceWindow` |
| 4125–4336 | 212 | — | &mut self | 33 | 8 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 17031–17218 | 188 | — | &self | 5 | 5 | `render_filter_field` | `impl WorkspaceWindow` |
| 22135–22321 | 187 | — | &mut self | 12 | 5 | `render_vault_switcher` | `impl WorkspaceWindow` |
| 20102–20270 | 169 | — | &mut self | 16 | 6 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 17220–17385 | 166 | — | &mut self | 9 | 8 | `render_sidebar` | `impl WorkspaceWindow` |
| 19133–19291 | 159 | — | &mut self | 10 | 8 | `render_document_breadcrumbs` | `impl WorkspaceWindow` |
| 8033–8183 | 151 | — | &mut self | 12 | 5 | `refresh_spotlight_fast` | `impl WorkspaceWindow` |
| 13258–13403 | 146 | — | &self | 14 | 4 | `scrollbar_metrics` | `impl WorkspaceWindow` |
| 23388–23529 | 142 | — | &mut self | 1 | 1 | `render_settings_overlay` | `impl WorkspaceWindow` |
| 22423–22563 | 141 | — | &mut self | 3 | 6 | `render_font_picker` | `impl WorkspaceWindow` |
| 8616–8754 | 139 | — | &mut self | 16 | 9 | `apply_search_result` | `impl WorkspaceWindow` |
| 21150–21282 | 133 | — | &mut self | 1 | 4 | `render_status` | `impl WorkspaceWindow` |
| 8485–8614 | 130 | — | &mut self | 15 | 5 | `maybe_dispatch_search` | `impl WorkspaceWindow` |
| 20473–20600 | 128 | — | &self | 8 | 2 | `render_find_field` | `impl WorkspaceWindow` |
| 6046–6168 | 123 | — | &mut self | 29 | 5 | `handle_rename_key` | `impl WorkspaceWindow` |
| 17593–17709 | 117 | — | &mut self | 5 | 6 | `render_outline_pane` | `impl WorkspaceWindow` |
| 19861–19977 | 117 | — | &mut self | 15 | 8 | `sync_editor_list` | `impl WorkspaceWindow` |
| 6504–6617 | 114 | — | &mut self | 14 | 6 | `spawn_file_operation` | `impl WorkspaceWindow` |
| 8320–8432 | 113 | — | &mut self | 14 | 5 | `activate_search_selection` | `impl WorkspaceWindow` |
| 19293–19404 | 112 | — | &mut self | 1 | 3 | `render_topbar` | `impl WorkspaceWindow` |
| 7621–7731 | 111 | — | &mut self | 22 | 4 | `handle_spotlight_key` | `impl WorkspaceWindow` |
| 9474–9576 | 103 | — | &mut self | 11 | 3 | `apply_find_replacement` | `impl WorkspaceWindow` |
| 5809–5910 | 102 | — | &mut self | 10 | 7 | `reveal_active_caret` | `impl WorkspaceWindow` |
| 12476–12576 | 101 | — | &mut self | 12 | 4 | `finish_tree_drag` | `impl WorkspaceWindow` |
| 23985–24081 | 97 | — | &mut self | 3 | 4 | `bounds_for_range` | `impl EntityInputHandler for WorkspaceWindow` |

_Showing 40 of 587 — raise `--max-rows` for the rest._

**Deepest nesting** — readability

| Lines | Len | Dep | Br | Name | Parent |
| --- | ---: | ---: | ---: | --- | --- |
| 15868–16390 | 523 | 11 | 28 | `render_tree` | `impl WorkspaceWindow` |
| 16392–16886 | 495 | 10 | 18 | `render_flat_files` | `impl WorkspaceWindow` |
| 19406–19630 | 225 | 10 | 10 | `render_tabbar` | `impl WorkspaceWindow` |
| 8616–8754 | 139 | 9 | 16 | `apply_search_result` | `impl WorkspaceWindow` |
| 6894–6988 | 95 | 9 | 16 | `handle_vault_switcher_key` | `impl WorkspaceWindow` |
| 18695–19131 | 437 | 8 | 11 | `render_global_search` | `impl WorkspaceWindow` |
| 11715–11993 | 279 | 8 | 31 | `apply_save_result` | `impl WorkspaceWindow` |
| 4377–4605 | 229 | 8 | 20 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 4125–4336 | 212 | 8 | 33 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 17220–17385 | 166 | 8 | 9 | `render_sidebar` | `impl WorkspaceWindow` |
| 19133–19291 | 159 | 8 | 10 | `render_document_breadcrumbs` | `impl WorkspaceWindow` |
| 19861–19977 | 117 | 8 | 15 | `sync_editor_list` | `impl WorkspaceWindow` |
| 10865–10943 | 79 | 8 | 8 | `start_pending_editor_scroll_tween` | `impl WorkspaceWindow` |
| 13847–13899 | 53 | 8 | 6 | `on_save_note` | `impl WorkspaceWindow` |
| 19756–19804 | 49 | 8 | 5 | `page_control` | `impl WorkspaceWindow` |
| 24162–24925 | 764 | 7 | 31 | `render` | `impl Render for EditorSurface` |
| 21567–22049 | 483 | 7 | 41 | `render_spotlight` | `impl WorkspaceWindow` |
| 3371–3825 | 455 | 7 | 58 | `apply_event` | `impl WorkspaceWindow` |
| 2350–2745 | 396 | 7 | 16 | `new` | `impl WorkspaceWindow` |
| 5809–5910 | 102 | 7 | 10 | `reveal_active_caret` | `impl WorkspaceWindow` |
| 4030–4123 | 94 | 7 | 13 | `handle_external_deltas` | `impl WorkspaceWindow` |
| 14725–14802 | 78 | 7 | 9 | `spawn_create_with_parent` | `impl WorkspaceWindow` |
| 12116–12190 | 75 | 7 | 4 | `spawn_workspace_switch` | `impl WorkspaceWindow` |
| 5741–5785 | 45 | 7 | 4 | `animate_far_offscreen_enter_to_caret` | `impl WorkspaceWindow` |
| 6214–6250 | 37 | 7 | 6 | `default_rename_stem` | `impl WorkspaceWindow` |
| 20102–20270 | 169 | 6 | 16 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 22423–22563 | 141 | 6 | 3 | `render_font_picker` | `impl WorkspaceWindow` |
| 17593–17709 | 117 | 6 | 5 | `render_outline_pane` | `impl WorkspaceWindow` |
| 6504–6617 | 114 | 6 | 14 | `spawn_file_operation` | `impl WorkspaceWindow` |
| 15772–15866 | 95 | 6 | 13 | `confirm_external_close_save` | `impl WorkspaceWindow` |
| 19979–20047 | 69 | 6 | 6 | `scroll_editor_to_top` | `impl WorkspaceWindow` |
| 13568–13625 | 58 | 6 | 3 | `animate_editor_scroll_to_progress` | `impl WorkspaceWindow` |
| 7061–7102 | 42 | 6 | 4 | `begin_search_input_pointer` | `impl WorkspaceWindow` |
| 7262–7303 | 42 | 6 | 4 | `begin_filter_pointer` | `impl WorkspaceWindow` |
| 3080–3113 | 34 | 6 | 1 | `confirm_code_copy` | `impl WorkspaceWindow` |
| 14867–14899 | 33 | 6 | 3 | `save_copy` | `impl WorkspaceWindow` |
| 3131–3158 | 28 | 6 | 2 | `drain_open_requests` | `impl WorkspaceWindow` |
| 14371–14391 | 21 | 6 | 6 | `on_paste_plain_text` | `impl WorkspaceWindow` |
| 14392–14411 | 20 | 6 | 6 | `on_select_all` | `impl WorkspaceWindow` |
| 14317–14334 | 18 | 6 | 6 | `on_copy` | `impl WorkspaceWindow` |

_Showing 40 of 587 — raise `--max-rows` for the rest._

**Most branches** — testability (`Cx` is `1 + Br`)

| Lines | Len | Br | Cx | Dep | Name | Parent |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| 3371–3825 | 455 | 58 | 59 | 7 | `apply_event` | `impl WorkspaceWindow` |
| 5245–5556 | 312 | 53 | 54 | 5 | `on_key_down` | `impl WorkspaceWindow` |
| 2747–3066 | 320 | 44 | 45 | 4 | `tick` | `impl WorkspaceWindow` |
| 21567–22049 | 483 | 41 | 42 | 7 | `render_spotlight` | `impl WorkspaceWindow` |
| 4125–4336 | 212 | 33 | 34 | 8 | `reindex_vault_deltas` | `impl WorkspaceWindow` |
| 24162–24925 | 764 | 31 | 32 | 7 | `render` | `impl Render for EditorSurface` |
| 11715–11993 | 279 | 31 | 32 | 8 | `apply_save_result` | `impl WorkspaceWindow` |
| 6046–6168 | 123 | 29 | 30 | 5 | `handle_rename_key` | `impl WorkspaceWindow` |
| 15868–16390 | 523 | 28 | 29 | 11 | `render_tree` | `impl WorkspaceWindow` |
| 7621–7731 | 111 | 22 | 23 | 4 | `handle_spotlight_key` | `impl WorkspaceWindow` |
| 4377–4605 | 229 | 20 | 21 | 8 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 20602–21073 | 472 | 19 | 20 | 4 | `render_find_in_file` | `impl WorkspaceWindow` |
| 16392–16886 | 495 | 18 | 19 | 10 | `render_flat_files` | `impl WorkspaceWindow` |
| 22655–23386 | 732 | 17 | 18 | 5 | `render_settings_content` | `impl WorkspaceWindow` |
| 2350–2745 | 396 | 16 | 17 | 7 | `new` | `impl WorkspaceWindow` |
| 20102–20270 | 169 | 16 | 17 | 6 | `prepare_editor_surface` | `impl WorkspaceWindow` |
| 8616–8754 | 139 | 16 | 17 | 9 | `apply_search_result` | `impl WorkspaceWindow` |
| 6894–6988 | 95 | 16 | 17 | 9 | `handle_vault_switcher_key` | `impl WorkspaceWindow` |
| 8485–8614 | 130 | 15 | 16 | 5 | `maybe_dispatch_search` | `impl WorkspaceWindow` |
| 19861–19977 | 117 | 15 | 16 | 8 | `sync_editor_list` | `impl WorkspaceWindow` |
| 13258–13403 | 146 | 14 | 15 | 4 | `scrollbar_metrics` | `impl WorkspaceWindow` |
| 6504–6617 | 114 | 14 | 15 | 6 | `spawn_file_operation` | `impl WorkspaceWindow` |
| 8320–8432 | 113 | 14 | 15 | 5 | `activate_search_selection` | `impl WorkspaceWindow` |
| 6738–6808 | 71 | 14 | 15 | 2 | `handle_global_search_key` | `impl WorkspaceWindow` |
| 9270–9325 | 56 | 14 | 15 | 4 | `handle_find_key` | `impl WorkspaceWindow` |
| 15772–15866 | 95 | 13 | 14 | 6 | `confirm_external_close_save` | `impl WorkspaceWindow` |
| 4030–4123 | 94 | 13 | 14 | 7 | `handle_external_deltas` | `impl WorkspaceWindow` |
| 22135–22321 | 187 | 12 | 13 | 5 | `render_vault_switcher` | `impl WorkspaceWindow` |
| 8033–8183 | 151 | 12 | 13 | 5 | `refresh_spotlight_fast` | `impl WorkspaceWindow` |
| 12476–12576 | 101 | 12 | 13 | 4 | `finish_tree_drag` | `impl WorkspaceWindow` |
| 23889–23983 | 95 | 12 | 13 | 3 | `replace_and_mark_text_in_range` | `impl EntityInputHandler for WorkspaceWindow` |
| 18695–19131 | 437 | 11 | 12 | 8 | `render_global_search` | `impl WorkspaceWindow` |
| 9474–9576 | 103 | 11 | 12 | 3 | `apply_find_replacement` | `impl WorkspaceWindow` |
| 23816–23887 | 72 | 11 | 12 | 4 | `replace_text_in_range` | `impl EntityInputHandler for WorkspaceWindow` |
| 8280–8318 | 39 | 11 | 12 | 2 | `execute_spotlight_command` | `impl WorkspaceWindow` |
| 19406–19630 | 225 | 10 | 11 | 10 | `render_tabbar` | `impl WorkspaceWindow` |
| 19133–19291 | 159 | 10 | 11 | 8 | `render_document_breadcrumbs` | `impl WorkspaceWindow` |
| 5809–5910 | 102 | 10 | 11 | 7 | `reveal_active_caret` | `impl WorkspaceWindow` |
| 6284–6378 | 95 | 10 | 11 | 2 | `commit_rename` | `impl WorkspaceWindow` |
| 14987–15046 | 60 | 10 | 11 | 5 | `maybe_persist_session` | `impl WorkspaceWindow` |

_Showing 40 of 587 — raise `--max-rows` for the rest._

**`.unwrap()` / `.expect()` sites** — panic paths

| Lines | Len | Sites | Name | Parent |
| --- | ---: | ---: | --- | --- |
| 6284–6378 | 95 | 2 | `commit_rename` | `impl WorkspaceWindow` |
| 1483–1521 | 39 | 2 | `get_or_insert_with` | `impl EditorPreparedBlockCache` |
| 1555–1590 | 36 | 2 | `get_or_insert_with` | `impl EditorShapedLineCache` |
| 1624–1659 | 36 | 2 | `get_or_insert_with` | `impl EditorNumberShapeCache` |
| 4377–4605 | 229 | 1 | `maybe_reconcile_index_health` | `impl WorkspaceWindow` |
| 14987–15046 | 60 | 1 | `maybe_persist_session` | `impl WorkspaceWindow` |
| 15063–15121 | 59 | 1 | `maybe_persist_decorations` | `impl WorkspaceWindow` |
| 6455–6469 | 15 | 1 | `advance_pending_file_operation` | `impl WorkspaceWindow` |
| 12088–12102 | 15 | 1 | `advance_pending_vault_switch` | `impl WorkspaceWindow` |

<a id="f0-graph"></a>

### Call graph

Edges are **name-level**, with one restriction that removes most of the noise: `self.foo(..)`
may only land on a method, and `foo(..)` / `Self::foo` on a free or associated function. A
call on any other receiver (`x.foo(..)`) draws **no edge**, because which type it lands on
needs type resolution — that is what stops `x.len()` from being attributed to a `len`
defined here. Trait methods called through the trait (`Render::render`) and items reached
from other modules draw no edge either.

587 node(s), 1074 resolved edge(s). 4619 distinct call(s) on a receiver other than
`self` were seen and left unresolved.

**Internal hubs** — called by at least 3 distinct items; a signature change ripples

| Name | Line | Kind | Callers | Called by (sample) |
| --- | ---: | --- | ---: | --- |
| `show_notice` | 3073 | method | 38 | `tick`, `apply_event`, `handle_external_deltas`, `navigate_to_file`, `navigate_history` |
| `reset_caret_blink` | 3068 | method | 29 | `navigate_to_file`, `open_empty_tab`, `activate_tab_flow`, `navigate_history`, `begin_editor_selection` |
| `editor_is_historical_preview` | 11586 | method | 21 | `capture_active_view_state`, `capture_live_view_state_if_changed`, `begin_editor_selection`, `begin_editor_click_selection`, `extend_editor_selection` |
| `mark_session_dirty` | 14977 | method | 19 | `apply_event`, `apply_reconciled_vault`, `navigate_to_file`, `open_empty_tab`, `activate_tab_flow` |
| `search_accepts_platform_input` | 6990 | method | 16 | `update_search_input_drag`, `on_undo`, `on_redo`, `on_copy`, `on_cut` |
| `vault_switcher_accepts_platform_input` | 6810 | method | 15 | `on_key_down`, `zoom_shortcut_targets_editor`, `on_copy`, `on_cut`, `on_paste` |
| `persist_app_settings` | 12616 | method | 15 | `toggle_loose_search`, `set_editor_font_size`, `toggle_reading_mode`, `toggle_show_markdown_source`, `toggle_read_only_mode` |
| `active_filter_target` | 7166 | method | 14 | `on_key_down`, `on_copy`, `on_cut`, `on_paste`, `on_paste_plain_text` |
| `normalized_search_input_utf16_range` | 7005 | method | 13 | `search_input_caret_utf16`, `begin_search_input_pointer`, `move_search_input_caret`, `move_search_input_caret_to_edge`, `replace_search_input_text` |
| `filter_field` | 7151 | method | 12 | `active_filter_target`, `filter_accepts_platform_input`, `filter_utf16_for_point`, `begin_filter_pointer`, `update_filter_drag` |
| `filter_field_mut` | 7159 | method | 12 | `focus_filter`, `release_filter_fields`, `begin_filter_pointer`, `update_filter_drag`, `move_filter_caret` |
| `find_accepts_platform_input` | 9578 | method | 12 | `on_copy`, `on_cut`, `on_paste`, `on_paste_plain_text`, `on_select_all` |
| `editor_is_read_only` | 10293 | method | 12 | `toggle_task_checkbox_at`, `on_key_down`, `editor_accepts_platform_input`, `apply_spell_popup_result`, `apply_find_replacement` |
| `invalidate_search_dispatch` | 7783 | method | 11 | `search_query_mutated`, `close_spotlight`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |
| `persist_vault_metadata` | 12578 | method | 10 | `apply_event`, `ensure_manual_tree_order_seeded`, `ensure_manual_flat_file_order_seeded`, `rewrite_vault_metadata_path_prefix`, `remove_vault_metadata_path_prefix` |
| `sync_reveal_to_active_cursor` | 5650 | method | 9 | `toggle_task_checkbox_at`, `on_key_down`, `platform_edit_applied`, `apply_markdown_wrap`, `apply_markdown_separator` |
| `refresh_spotlight_fast` | 8033 | method | 9 | `apply_reconciled_vault`, `search_query_mutated`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |
| `editor_focus_mode_active` | 19662 | method | 9 | `navigate_to_file`, `maybe_dispatch_minimap`, `minimap_should_reserve`, `persist_vault_presentation`, `render_topbar` |
| `normalized_vault_switcher_utf16_range` | 6814 | method | 8 | `vault_switcher_caret_utf16`, `replace_vault_switcher_text`, `handle_vault_switcher_key`, `vault_switcher_selected_text`, `text_for_range` |
| `queue_save` | 11664 | method | 8 | `begin_file_operation`, `maybe_autosave`, `apply_save_result`, `request_vault_switch`, `on_save_note` |
| `scrollbar_metrics` | 13258 | method | 8 | `minimap_scroll_progress`, `begin_minimap_gesture`, `update_minimap_drag`, `begin_scrollbar_drag`, `jump_scrollbar_from_pointer` |
| `show_read_only_edit_notice` | 10320 | method | 7 | `on_key_down`, `apply_spell_popup_result`, `apply_find_replacement`, `cut_editor_selection`, `paste_editor_clipboard_inner` |
| `show_find_event` | 3115 | method | 6 | `replace_active_find_match`, `replace_active_find_match_and_navigate`, `replace_all_find_matches`, `apply_find_replacement`, `apply_find_result` |
| `capture_active_view_state` | 4788 | method | 6 | `navigate_to_file`, `open_empty_tab`, `activate_tab_flow`, `navigate_history`, `close_tab` |
| `release_filter_fields` | 7251 | method | 6 | `begin_search_input_pointer`, `open_find_in_file`, `open_find_replace`, `on_quick_open`, `activate_global_search` |
| `refresh_global_search_fast` | 8185 | method | 6 | `apply_reconciled_vault`, `search_query_mutated`, `search_as_typed`, `accept_search_suggestion`, `search_options_changed` |
| `live_find_matches` | 9618 | method | 6 | `replace_active_find_match`, `replace_active_find_match_and_navigate`, `replace_all_find_matches`, `navigate_find_match`, `reveal_find_match` |
| `navigate_to_file` | 4644 | method | 5 | `apply_event`, `spawn_open_note`, `activate_search_selection`, `open_link_at`, `activate_search_result_row` |
| `restore_active_view_state` | 4876 | method | 5 | `apply_event`, `navigate_to_file`, `activate_tab_flow`, `navigate_history`, `close_tab` |
| `platform_edit_applied` | 5605 | method | 5 | `replace_spelling`, `apply_find_replacement`, `paste_editor_clipboard_inner`, `replace_text_in_range`, `replace_and_mark_text_in_range` |
| `commit_rename` | 6284 | method | 5 | `on_tree_click`, `handle_rename_key`, `on_quick_open`, `activate_global_search`, `toggle_editor_focus_mode` |
| `replace_vault_switcher_text` | 6845 | method | 5 | `handle_vault_switcher_key`, `cut_vault_switcher_selection`, `paste_vault_switcher_clipboard`, `replace_text_in_range`, `replace_and_mark_text_in_range` |
| `search_input_caret_utf16` | 7013 | method | 5 | `search_input_utf16_for_point`, `update_search_input_drag`, `delete_search_input_text`, `render_global_search`, `render_spotlight` |
| `set_search_input_selection` | 7027 | method | 5 | `begin_search_input_pointer`, `update_search_input_drag`, `move_search_input_caret`, `move_search_input_caret_to_edge`, `replace_search_input_text` |
| `replace_search_input_text` | 7548 | method | 5 | `delete_search_input_text`, `cut_search_input_selection`, `paste_search_input_clipboard`, `replace_text_in_range`, `replace_and_mark_text_in_range` |
| `reset_minimap_for_navigation` | 10338 | method | 5 | `reload_document_preserving_view`, `navigate_to_file`, `open_empty_tab`, `activate_tab_flow`, `navigate_history` |
| `apply_markdown_wrap` | 13953 | method | 5 | `on_key_down`, `on_toggle_bold`, `on_toggle_italic`, `on_toggle_strikethrough`, `on_toggle_inline_code` |
| `schedule_session_write` | 14968 | method | 5 | `capture_active_view_state`, `capture_live_view_state_if_changed`, `mark_session_dirty`, `capture_sidebar_view_state_if_changed`, `finish_scroll_editor_to_top` |
| `request_sidebar_reveal_for_active_file` | 15234 | method | 5 | `navigate_to_file`, `activate_tab_flow`, `navigate_history`, `enter_sidebar_file_view`, `close_tab` |
| `ensure_note_loaded` | 4607 | method | 4 | `navigate_to_file`, `activate_tab_flow`, `navigate_history`, `close_tab` |

_Showing 40 of 85 — raise `--max-rows` for the rest._

_11 name(s) reached the caller threshold but are defined more than once (`next_stamp`, `compact_lru_if_needed`, `prune`, `next_stamp`, `compact_lru_if_needed`, `prune`, `next_stamp`, `compact_lru_if_needed`, `prune`, `new`, `new`), so their
in-degree describes the name rather than any one function. They are listed under the
collisions below instead._

**Widest fan-out** — calls at least 10 other items in this file; the orchestrators, and
the places where a missing seam shows

| Name | Lines | Len | Callees | Calls (sample) |
| --- | --- | ---: | ---: | --- |
| `render` | 24929–25166 | 238 | 55 | `editor_focus_mode_active`, `on_close_tab`, `on_copy`, `on_cut`, `on_find_in_file`, `on_insert_separator` |
| `tick` | 2747–3066 | 320 | 30 | `apply_deferred_session_dirty`, `apply_event`, `apply_find_result`, `apply_minimap_result`, `apply_save_result`, `apply_search_highlight_result` |
| `on_key_down` | 5245–5556 | 312 | 26 | `active_caret_is_far_offscreen`, `active_filter_target`, `animate_far_offscreen_enter_to_caret`, `apply_markdown_wrap`, `cancel_pending_caret_reveal`, `close_find_in_file` |
| `apply_event` | 3371–3825 | 455 | 16 | `advance_pending_file_operation`, `apply_pending_search_jump`, `apply_reconciled_vault`, `begin_rename_on`, `close_pending_tabs_for_document`, `expand_tree_ancestors_for_file` |
| `apply_save_result` | 11715–11993 | 279 | 13 | `advance_pending_file_operation`, `advance_pending_vault_switch`, `cancel_pending_file_operation_for`, `cancel_pending_vault_switch_for`, `close_pending_tabs_for_document`, `confirm_external_close_save` |
| `navigate_to_file` | 4644–4694 | 51 | 12 | `apply_pending_search_jump`, `capture_active_view_state`, `editor_focus_mode_active`, `ensure_note_loaded`, `mark_session_dirty`, `persist_vault_presentation` |
| `execute_spotlight_command` | 8280–8318 | 39 | 11 | `close_spotlight`, `enter_current_file_spotlight_scope`, `mark_session_dirty`, `on_new_folder`, `on_new_note`, `on_open_settings` |
| `render_sidebar` | 17220–17385 | 166 | 11 | `collapse_tree_button`, `new_folder_button`, `new_note_button`, `render_flat_files`, `render_global_search`, `render_sidebar_filter` |
| `prepare_editor_surface` | 20102–20270 | 169 | 11 | `cancel_pending_caret_reveal`, `centre_editor_list_on_top`, `centred_scroll_row_offset`, `document_language_for_path`, `editor_block_for_offset`, `ensure_active_caret_visible_after_edit` |
| `replace_text_in_range` | 23816–23887 | 72 | 11 | `active_filter_target`, `editor_is_read_only`, `find_accepts_platform_input`, `platform_edit_applied`, `replace_filter_text`, `replace_find_text` |
| `replace_and_mark_text_in_range` | 23889–23983 | 95 | 11 | `active_filter_target`, `editor_is_read_only`, `find_accepts_platform_input`, `platform_edit_applied`, `replace_filter_text`, `replace_find_text` |
| `handle_spotlight_key` | 7621–7731 | 111 | 10 | `activate_search_selection`, `apply_search_input_history`, `close_spotlight`, `delete_search_input_text`, `enter_current_file_spotlight_scope`, `enter_spotlight_scope` |
| `on_copy` | 14317–14334 | 18 | 10 | `active_filter_target`, `copy_editor_selection`, `copy_filter_selection`, `copy_find_selection`, `copy_rename_selection`, `copy_search_input_selection` |
| `on_cut` | 14335–14352 | 18 | 10 | `active_filter_target`, `cut_editor_selection`, `cut_filter_selection`, `cut_find_selection`, `cut_rename_selection`, `cut_search_input_selection` |
| `on_paste` | 14353–14370 | 18 | 10 | `active_filter_target`, `find_accepts_platform_input`, `paste_editor_clipboard`, `paste_filter_clipboard`, `paste_find_clipboard`, `paste_rename_clipboard` |
| `on_paste_plain_text` | 14371–14391 | 21 | 10 | `active_filter_target`, `find_accepts_platform_input`, `paste_editor_clipboard_literal`, `paste_filter_clipboard`, `paste_find_clipboard`, `paste_rename_clipboard` |
| `on_select_all` | 14392–14411 | 20 | 10 | `active_filter_target`, `find_accepts_platform_input`, `search_accepts_platform_input`, `select_all_editor`, `select_all_filter`, `select_all_find` |

**Name collisions** — the same name defined more than once. Every edge to an
`ambiguous` name is ambiguous in this map; a `cfg` alternative pair is one function
per target and is not.

| Name | Definitions | Note | Locations |
| --- | ---: | --- | --- |
| `compact_lru_if_needed` | 3 | ambiguous | impl EditorPreparedBlockCache:1523, impl EditorShapedLineCache:1592, impl EditorNumberShapeCache:1661 |
| `get_or_insert_with` | 3 | ambiguous | impl EditorPreparedBlockCache:1483, impl EditorShapedLineCache:1555, impl EditorNumberShapeCache:1624 |
| `new` | 2 | ambiguous | impl EditorSurface:1711, impl WorkspaceWindow:2350 |
| `next_stamp` | 3 | ambiguous | impl EditorPreparedBlockCache:1478, impl EditorShapedLineCache:1550, impl EditorNumberShapeCache:1619 |
| `prune` | 3 | ambiguous | impl EditorPreparedBlockCache:1531, impl EditorShapedLineCache:1600, impl EditorNumberShapeCache:1669 |
| `render` | 2 | ambiguous | impl Render for EditorSurface:24162, impl Render for WorkspaceWindow:24929 |
| `title` | 2 | ambiguous | impl SettingsSection:783, impl FontSettingTarget:832 |

**Isolated** — 31 item(s) with no edge in either direction: never called from this file and
calling nothing in it. Dead-code candidates, or entry points reached from outside (trait
dispatch, other modules, callbacks).

<details><summary>Show</summary>

| Name | Kind | Lines | Vis | Parent |
|---|---|---|---|---|
| `title` | method | 783–794 | — | `impl SettingsSection` |
| `preference` | method | 796–807 | — | `impl SettingsSection` |
| `title` | method | 832–839 | — | `impl FontSettingTarget` |
| `source` | method | 956–963 | — | `impl FileOperationKind` |
| `progress_message` | method | 965–972 | — | `impl FileOperationKind` |
| `index_for_position` | method | 1216–1236 | — | `impl EditorTextLayout` |
| `block` | method | 1253–1255 | — | `impl EditorBlockLayout` |
| `get` | method | 1444–1456 | — | `impl EditorTableMetricsCache` |
| `insert` | method | 1458–1474 | — | `impl EditorTableMetricsCache` |
| `confirm_code_copy` | method | 3080–3113 | — | `impl WorkspaceWindow` |
| `begin_move` | method | 6619–6632 | — | `impl WorkspaceWindow` |
| `reveal_in_file_manager` | method | 6697–6712 | — | `impl WorkspaceWindow` |
| `end_search_input_drag` | method | 7135–7137 | — | `impl WorkspaceWindow` |
| `end_filter_drag` | method | 7329–7331 | — | `impl WorkspaceWindow` |
| `set_find_options` | method | 9715–9728 | — | `impl WorkspaceWindow` |
| `toggle_find_bar_width` | method | 9939–9943 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_list_offset` | method | 10611–10632 | — | `impl WorkspaceWindow` |
| `live_position_for_historical_offset` | method | 11597–11624 | — | `impl WorkspaceWindow` |
| `begin_tree_drag_candidate` | method | 12444–12456 | — | `impl WorkspaceWindow` |
| `update_tree_drag` | method | 12458–12474 | — | `impl WorkspaceWindow` |
| `close_settings` | method | 12820–12826 | — | `impl WorkspaceWindow` |
| `begin_sidebar_resize` | method | 12828–12831 | — | `impl WorkspaceWindow` |
| `update_sidebar_resize` | method | 12845–12857 | — | `impl WorkspaceWindow` |
| `begin_right_pane_resize` | method | 12928–12936 | — | `impl WorkspaceWindow` |
| `update_right_pane_resize` | method | 12944–12958 | — | `impl WorkspaceWindow` |
| `context_create_parent` | method | 14715–14723 | — | `impl WorkspaceWindow` |
| `install_sidebar_scroll_handlers` | method | 15302–15350 | — | `impl WorkspaceWindow` |
| `begin_activity_rail_drag` | method | 16933–16939 | — | `impl WorkspaceWindow` |
| `update_activity_rail_drag` | method | 16941–16957 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_bottom` | method | 20071–20100 | — | `impl WorkspaceWindow` |
| `focus_handle` | method | 24150–24152 | — | `impl Focusable for WorkspaceWindow` |

</details>

<a id="f0-clusters"></a>

### Extraction clusters

Weakly connected components of the name-level call graph. A cluster is a set of items that
only talk to each other — the natural seam to cut. A single giant component is itself the
finding: nothing in the file is separable yet.

| Items | Span | Lines | % file | Sample |
| ---: | --- | ---: | ---: | --- |
| 548 | 809–25166 | 22324 | 88.4% | `from_preference`, `plugin_manifest_color`, `len`, `line_height` |

<details><summary>Cluster membership</summary>

**Cluster 1 — 548 items**

- `from_preference` — 809–820
- `plugin_manifest_color` — 845–859
- `len` — 1001–1006
- `line_height` — 1008–1013
- `bounds` — 1015–1022
- `position_for_index` — 1024–1036
- `starts_a_wrapped_row` — 1038–1059
- `caret_position_for_index` — 1061–1076
- `spoken_row_extent` — 1078–1130
- `range_row_rects` — 1132–1214
- `text` — 1315–1323
- `next_stamp` — 1478–1481
- `get_or_insert_with` — 1483–1521
- `compact_lru_if_needed` — 1523–1529
- `prune` — 1531–1546
- `next_stamp` — 1550–1553
- `get_or_insert_with` — 1555–1590
- `compact_lru_if_needed` — 1592–1598
- `prune` — 1600–1615
- `next_stamp` — 1619–1622
- `get_or_insert_with` — 1624–1659
- `compact_lru_if_needed` — 1661–1667
- `prune` — 1669–1684
- `new` — 1711–1728
- `projection_generation` — 1730–1740
- `typography_generation` — 1742–1762
- `editor_text_metrics` — 1764–1801
- `new` — 2350–2745
- `tick` — 2747–3066
- `reset_caret_blink` — 3068–3071
- `show_notice` — 3073–3078
- `show_find_event` — 3115–3129
- `drain_open_requests` — 3131–3158
- `spawn_import_external_paths` — 3160–3208
- `vault_display_name` — 3251–3260
- `drain_media_session_events` — 3262–3300
- `sync_media_session` — 3302–3359
- `active_document_file_name` — 3361–3369
- `apply_event` — 3371–3825
- `apply_reconciled_vault` — 3827–3899
- `request_external_observation` — 3901–3917
- `revalidate_active_document_on_activation` — 3919–3942
- `reload_document_preserving_view` — 3944–3992
- `revalidate_loaded_documents_from_hints` — 3994–4028
- `handle_external_deltas` — 4030–4123
- `reindex_vault_deltas` — 4125–4336
- `expected_search_index_files` — 4338–4375
- `maybe_reconcile_index_health` — 4377–4605
- `ensure_note_loaded` — 4607–4642
- `navigate_to_file` — 4644–4694
- `spawn_open_note` — 4696–4699
- `open_empty_tab` — 4701–4713
- `activate_tab_flow` — 4715–4746
- `navigate_history` — 4748–4786
- `capture_active_view_state` — 4788–4819
- `capture_live_view_state_if_changed` — 4821–4874
- `restore_active_view_state` — 4876–4924
- `on_tree_click` — 4926–4956
- `toggle_tree_folder` — 4958–4971
- `on_tree_double_click` — 4973–4988
- _… and 488 more_

</details>

**Name-prefix regions of `impl WorkspaceWindow`** — the first `snake_case` word of each method name.
A cheap view of the themes the impl mixes; a prefix with many methods and many lines is
a module waiting to be extracted. Percentages are of the impl's method lines, not of its
whole span.

| Prefix | Methods | Lines | % of methods | Span |
| --- | ---: | ---: | ---: | --- |
| `render_…` | 37 | 5864 | 28.3% | 13671–23598 |
| `apply_…` | 21 | 1550 | 7.5% | 3371–22379 |
| `maybe_…` | 9 | 721 | 3.5% | 4377–15121 |
| `editor_…` | 31 | 716 | 3.5% | 5132–19666 |
| `on_…` | 42 | 708 | 3.4% | 4926–14903 |
| `handle_…` | 9 | 646 | 3.1% | 4030–9325 |
| `begin_…` | 18 | 495 | 2.4% | 5023–20445 |
| `request_…` | 15 | 468 | 2.3% | 3901–15735 |
| `new_…` | 3 | 454 | 2.2% | 2350–18331 |
| `spawn_…` | 9 | 385 | 1.9% | 3160–15633 |
| `sync_…` | 10 | 374 | 1.8% | 3302–19977 |
| `tick_…` | 2 | 355 | 1.7% | 2747–5218 |
| `replace_…` | 8 | 289 | 1.4% | 6845–9713 |
| `reveal_…` | 9 | 278 | 1.3% | 3218–18672 |
| `toggle_…` | 18 | 250 | 1.2% | 4958–19733 |
| `update_…` | 10 | 246 | 1.2% | 5143–20471 |
| `scroll_…` | 7 | 236 | 1.1% | 9945–20100 |
| `refresh_…` | 3 | 230 | 1.1% | 7996–8227 |
| `activate_…` | 5 | 227 | 1.1% | 4715–18693 |
| `prepare_…` | 2 | 220 | 1.1% | 18557–20270 |
| `reindex_…` | 1 | 212 | 1.0% | 4125–4336 |
| `finish_…` | 6 | 211 | 1.0% | 5578–20069 |
| `rail_…` | 6 | 211 | 1.0% | 18037–21383 |
| `set_…` | 11 | 173 | 0.8% | 6836–22367 |
| `minimap_…` | 9 | 167 | 0.8% | 10453–11466 |
| `capture_…` | 5 | 163 | 0.8% | 4788–15608 |
| `move_…` | 7 | 161 | 0.8% | 5912–14592 |
| `scrollbar_…` | 2 | 160 | 0.8% | 11425–13403 |
| `navigate_…` | 3 | 141 | 0.7% | 4644–9918 |
| `open_…` | 7 | 138 | 0.7% | 4701–12818 |
| `search_…` | 10 | 133 | 0.6% | 6990–14213 |
| `confirm_…` | 2 | 129 | 0.6% | 3080–15866 |
| `settings_…` | 4 | 128 | 0.6% | 22381–22653 |
| `find_…` | 7 | 117 | 0.6% | 9255–20414 |
| `page_…` | 2 | 116 | 0.6% | 10973–19804 |
| `animate_…` | 2 | 103 | 0.5% | 5741–13625 |
| `paste_…` | 8 | 101 | 0.5% | 6193–14298 |
| `close_…` | 6 | 99 | 0.5% | 7762–14933 |
| `ensure_…` | 5 | 98 | 0.5% | 4607–12253 |
| `right_…` | 5 | 96 | 0.5% | 12868–17845 |
| `commit_…` | 1 | 95 | 0.5% | 6284–6378 |
| `status_…` | 3 | 92 | 0.4% | 17847–21148 |
| `place_…` | 2 | 88 | 0.4% | 12326–12414 |
| `cut_…` | 6 | 79 | 0.4% | 6181–14229 |
| `start_…` | 1 | 79 | 0.4% | 10865–10943 |
| `queue_…` | 3 | 75 | 0.4% | 5669–15758 |
| `restore_…` | 3 | 75 | 0.4% | 4876–15547 |
| `active_…` | 4 | 74 | 0.4% | 3361–8961 |
| `sidebar_…` | 4 | 74 | 0.4% | 7181–18035 |
| `reload_…` | 2 | 73 | 0.4% | 3944–14861 |
| `remove_…` | 2 | 70 | 0.3% | 12295–15712 |
| `drain_…` | 2 | 67 | 0.3% | 3131–3300 |
| `collapse_…` | 1 | 63 | 0.3% | 17949–18011 |
| `enter_…` | 3 | 63 | 0.3% | 8229–12687 |
| `focus_…` | 3 | 62 | 0.3% | 6252–20370 |
| `show_…` | 5 | 61 | 0.3% | 3073–12661 |
| `top_…` | 1 | 60 | 0.3% | 18333–18392 |
| `revalidate_…` | 2 | 59 | 0.3% | 3919–4028 |
| `copy_…` | 6 | 57 | 0.3% | 6170–14221 |
| `filter_…` | 5 | 55 | 0.3% | 7151–7232 |
| `edit_…` | 1 | 51 | 0.2% | 14412–14462 |
| `arm_…` | 2 | 50 | 0.2% | 6483–13490 |
| `select_…` | 6 | 50 | 0.2% | 6205–14315 |
| `install_…` | 1 | 49 | 0.2% | 15302–15350 |
| `persist_…` | 3 | 47 | 0.2% | 12578–12626 |
| `record_…` | 1 | 46 | 0.2% | 11313–11358 |
| `external_…` | 2 | 44 | 0.2% | 7877–7956 |
| `extend_…` | 2 | 43 | 0.2% | 5103–5243 |
| `cancel_…` | 4 | 42 | 0.2% | 5691–12114 |
| `live_…` | 2 | 42 | 0.2% | 9618–11624 |
| `clear_…` | 4 | 41 | 0.2% | 7364–9866 |
| `spell_…` | 1 | 41 | 0.2% | 8963–9003 |
| `end_…` | 6 | 39 | 0.2% | 5127–13669 |
| `execute_…` | 1 | 39 | 0.2% | 8280–8318 |
| `rewrite_…` | 1 | 39 | 0.2% | 12255–12293 |
| `expected_…` | 1 | 38 | 0.2% | 4338–4375 |
| `default_…` | 1 | 37 | 0.2% | 6214–6250 |
| `detach_…` | 1 | 37 | 0.2% | 15635–15671 |
| `ordered_…` | 2 | 37 | 0.2% | 16888–16925 |
| `vault_…` | 4 | 36 | 0.2% | 3251–14165 |
| `reobserve_…` | 1 | 34 | 0.2% | 7915–7948 |
| `centre_…` | 2 | 33 | 0.2% | 10691–17591 |
| `save_…` | 1 | 33 | 0.2% | 14867–14899 |
| `jump_…` | 1 | 31 | 0.1% | 13429–13459 |
| `zoom_…` | 1 | 31 | 0.1% | 10157–10187 |
| `advance_…` | 2 | 30 | 0.1% | 6455–12102 |
| `tree_…` | 1 | 30 | 0.1% | 17918–17947 |
| `history_…` | 1 | 29 | 0.1% | 19831–19859 |
| `keep_…` | 1 | 29 | 0.1% | 14804–14832 |
| `disable_…` | 1 | 28 | 0.1% | 15256–15283 |
| `reconcile_…` | 1 | 27 | 0.1% | 12416–12442 |
| `reorder_…` | 1 | 27 | 0.1% | 16987–17013 |
| `centred_…` | 1 | 26 | 0.1% | 10664–10689 |
| `delete_…` | 2 | 26 | 0.1% | 7356–7619 |
| `expand_…` | 1 | 26 | 0.1% | 15207–15232 |
| `platform_…` | 1 | 25 | 0.1% | 5605–5629 |
| `markdown_…` | 1 | 24 | 0.1% | 13928–13951 |
| `resolve_…` | 1 | 23 | 0.1% | 9829–9851 |
| `display_…` | 3 | 22 | 0.1% | 7958–7994 |
| `current_…` | 2 | 21 | 0.1% | 7733–11639 |
| `document_…` | 2 | 20 | 0.1% | 7964–15617 |
| `adjust_…` | 1 | 19 | 0.1% | 22332–22350 |
| `schedule_…` | 2 | 18 | 0.1% | 14968–15057 |
| `settle_…` | 1 | 18 | 0.1% | 11372–11389 |
| `managed_…` | 1 | 17 | 0.1% | 15737–15753 |
| `rebase_…` | 1 | 17 | 0.1% | 5587–5603 |
| `accept_…` | 1 | 15 | 0.1% | 7810–7824 |
| `cycle_…` | 1 | 15 | 0.1% | 14683–14697 |
| `flat_…` | 1 | 14 | 0.1% | 15415–15428 |
| `normalized_…` | 2 | 14 | 0.1% | 6814–7011 |
| `keystroke_…` | 1 | 13 | 0.1% | 10306–10318 |
| `reset_…` | 2 | 13 | 0.1% | 3068–10346 |
| `mark_…` | 2 | 12 | 0.1% | 14977–15061 |
| `invalidate_…` | 1 | 11 | 0.1% | 7783–7793 |
| `is_…` | 1 | 10 | 0.0% | 7866–7875 |
| `leave_…` | 1 | 10 | 0.0% | 8269–8278 |
| `release_…` | 1 | 10 | 0.0% | 7251–7260 |
| `context_…` | 1 | 9 | 0.0% | 14715–14723 |
| `formatting_…` | 1 | 9 | 0.0% | 13918–13926 |
| `prune_…` | 1 | 9 | 0.0% | 14935–14943 |
| `step_…` | 1 | 9 | 0.0% | 10189–10197 |
| `font_…` | 1 | 8 | 0.0% | 22323–22330 |
| `insert_…` | 1 | 8 | 0.0% | 9681–9688 |
| `file_…` | 1 | 7 | 0.0% | 3210–3216 |
| `caret_…` | 1 | 6 | 0.0% | 9418–9423 |
| `activity_…` | 1 | 5 | 0.0% | 16927–16931 |
| `stop_…` | 1 | 3 | 0.0% | 5220–5222 |

<a id="f0-docs"></a>

### Documentation coverage

266 / 825 (32.2%) of documentable items carry a doc comment. `use`, module attributes and
unparsed items are excluded; struct fields and enum variants are counted separately, per
field.

| Kind | Items | Documented | Coverage | Doc lines |
| --- | ---: | ---: | ---: | ---: |
| fn | 1 | 0 | 0.0% | 0 |
| method | 586 | 193 | 32.9% | 1305 |
| struct | 48 | 10 | 20.8% | 54 |
| enum | 15 | 3 | 20.0% | 17 |
| type alias | 2 | 2 | 100.0% | 12 |
| impl | 12 | 0 | 0.0% | 0 |
| trait impl | 5 | 0 | 0.0% | 0 |
| const | 128 | 58 | 45.3% | 271 |
| mod | 28 | 0 | 0.0% | 0 |

**Non-private items with no doc comment** — 3 of them

| Lines | Vis | Kind | Name | Parent |
| --- | --- | --- | --- | --- |
| 1938–2330 | pub | struct | `WorkspaceWindow` | — |
| 2350–2745 | pub | method | `new` | `impl WorkspaceWindow` |
| 25175–25175 | pub(crate) | mod | `text_utf16` | — |

**Undocumented methods of `impl WorkspaceWindow`** — 351 of 539 methods

<details><summary>Show</summary>

| Lines | Len | Name |
|---|---:|---|
| 2350–2745 | 396 | `new` |
| 2747–3066 | 320 | `tick` |
| 3068–3071 | 4 | `reset_caret_blink` |
| 3073–3078 | 6 | `show_notice` |
| 3371–3825 | 455 | `apply_event` |
| 3827–3899 | 73 | `apply_reconciled_vault` |
| 3901–3917 | 17 | `request_external_observation` |
| 3944–3992 | 49 | `reload_document_preserving_view` |
| 3994–4028 | 35 | `revalidate_loaded_documents_from_hints` |
| 4030–4123 | 94 | `handle_external_deltas` |
| 4125–4336 | 212 | `reindex_vault_deltas` |
| 4338–4375 | 38 | `expected_search_index_files` |
| 4377–4605 | 229 | `maybe_reconcile_index_health` |
| 4607–4642 | 36 | `ensure_note_loaded` |
| 4644–4694 | 51 | `navigate_to_file` |
| 4696–4699 | 4 | `spawn_open_note` |
| 4701–4713 | 13 | `open_empty_tab` |
| 4715–4746 | 32 | `activate_tab_flow` |
| 4748–4786 | 39 | `navigate_history` |
| 4788–4819 | 32 | `capture_active_view_state` |
| 4821–4874 | 54 | `capture_live_view_state_if_changed` |
| 4876–4924 | 49 | `restore_active_view_state` |
| 4926–4956 | 31 | `on_tree_click` |
| 4958–4971 | 14 | `toggle_tree_folder` |
| 4973–4988 | 16 | `on_tree_double_click` |
| 4990–5021 | 32 | `toggle_task_checkbox_at` |
| 5023–5062 | 40 | `begin_editor_selection` |
| 5064–5101 | 38 | `begin_editor_click_selection` |
| 5103–5125 | 23 | `extend_editor_selection` |
| 5127–5130 | 4 | `end_editor_selection` |
| 5220–5222 | 3 | `stop_editor_drag_autoscroll` |
| 5245–5556 | 312 | `on_key_down` |
| 5558–5576 | 19 | `editor_accepts_platform_input` |
| 5578–5585 | 8 | `finish_ime_composition` |
| 5587–5603 | 17 | `rebase_spellcheck_cache_after_edit` |
| 5605–5629 | 25 | `platform_edit_applied` |
| 5650–5667 | 18 | `sync_reveal_to_active_cursor` |
| 5669–5689 | 21 | `queue_active_caret_reveal_after_layout` |
| 5691–5698 | 8 | `cancel_pending_caret_reveal` |
| 5700–5739 | 40 | `active_caret_is_far_offscreen` |

</details>

_Showing 40 of 351 — raise `--max-rows` for the rest._

<a id="f0-pub"></a>

### Visibility surface

`pub` — reachable from outside the crate. This is the file's contract with the rest of the
program; everything here is a change that can break a caller you cannot see.

| Lines | Kind | Name | Signature | Doc |
| --- | --- | --- | --- | --- |
| 673–673 | use | `landing::LandingWindow` | — | — |
| 843–843 | use | `settings::SettingsWindow` | — | — |
| 1938–2330 | struct | `WorkspaceWindow` | `struct WorkspaceWindow` | — |
| 2350–2745 | method | `new` | `pub fn new(init: WorkspaceInit, app: AppModel, window: &mut Window, cx: &mut Context<Self>) -> Self` | — |

`pub(crate)` / `pub(super)` / `pub(in …)` — visible outside their module but not outside the
crate.

| Lines | Vis | Kind | Name | Signature |
| --- | --- | --- | --- | --- |
| 25175–25175 | pub(crate) | mod | `text_utf16` | — |

<a id="f0-imports"></a>

### Imports

29 `use` declaration(s) expanding to 371 imported path(s), from 28 root(s).

| Root | Kind | Paths | Lines |
| --- | --- | ---: | --- |
| `async_channel` | external | 2 | 83–83 |
| `caption` | external | 1 | 305–305 |
| `chrome_helpers` | external | 1 | 366–366 |
| `crate` | internal | 158 | 1–4 |
| `editor_page_math` | external | 1 | 619–619 |
| `editor_pointer` | external | 1 | 25173–25173 |
| `editor_render` | external | 1 | 24159–24159 |
| `editor_scroll` | external | 1 | 25189–25189 |
| `editor_shaping` | external | 1 | 1259–1259 |
| `external_flat` | external | 1 | 653–653 |
| `find_helpers` | external | 1 | 25170–25170 |
| `fmt` | external | 1 | 650–650 |
| `gpui` | external | 58 | 84–84 |
| `inkvault_core` | external | 105 | 94–94 |
| `inkvault_search_index` | external | 12 | 137–137 |
| `landing` | external | 1 | 673–673 |
| `lifecycle_helpers` | external | 1 | 25236–25236 |
| `overlays` | external | 1 | 745–745 |
| `read_aloud_helpers` | external | 1 | 25195–25195 |
| `rename_helpers` | external | 1 | 25179–25179 |
| `search_helpers` | external | 1 | 616–616 |
| `settings` | external | 1 | 843–843 |
| `std` | std | 14 | 142–142 |
| `table_layout` | external | 1 | 24156–24156 |
| `text_measure` | external | 1 | 670–670 |
| `text_utf16` | external | 1 | 25176–25176 |
| `ui_scale` | external | 1 | 25192–25192 |
| `vault_paths` | external | 1 | 25239–25239 |

<details><summary>Every imported path</summary>

**`async_channel`** — external

- L83 — `async_channel::Receiver`
- L83 — `async_channel::Sender`

**`caption`** — external

- L305 — `caption::*`

**`chrome_helpers`** — external

- L366 — `chrome_helpers::*`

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

**`editor_page_math`** — external

- L619 — `editor_page_math::*`

**`editor_pointer`** — external

- L25173 — `editor_pointer::*`

**`editor_render`** — external

- L24159 — `editor_render::*`

**`editor_scroll`** — external

- L25189 — `editor_scroll::*`

**`editor_shaping`** — external

- L1259 — `editor_shaping::*`

**`external_flat`** — external

- L653 — `external_flat::*`

**`find_helpers`** — external

- L25170 — `find_helpers::*`

**`fmt`** — external

- L650 — `fmt::*`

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

**`landing`** — external

- L673 — `landing::LandingWindow`

**`lifecycle_helpers`** — external

- L25236 — `lifecycle_helpers::*`

**`overlays`** — external

- L745 — `overlays::*`

**`read_aloud_helpers`** — external

- L25195 — `read_aloud_helpers::*`

**`rename_helpers`** — external

- L25179 — `rename_helpers::*`

**`search_helpers`** — external

- L616 — `search_helpers::*`

**`settings`** — external

- L843 — `settings::SettingsWindow`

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

**`table_layout`** — external

- L24156 — `table_layout::*`

**`text_measure`** — external

- L670 — `text_measure::*`

**`text_utf16`** — external

- L25176 — `text_utf16::*`

**`ui_scale`** — external

- L25192 — `ui_scale::*`

**`vault_paths`** — external

- L25239 — `vault_paths::*`

</details>

<a id="f0-audit"></a>

### Unsafe, panics and unwraps

0 `unsafe` item(s) and 0 `unsafe` block(s). Every one of them is a promise the compiler
is not checking.

3 panic-capable site(s) — `panic!`, `unreachable!`, `assert*`, `todo!`, `unimplemented!` —
of which 0 are `todo!`/`unimplemented!`. 0 are inside tests, 3 in production code.

| Line | Macro | Scope | In |
| --- | --- | --- | --- |
| 6557 | `unreachable!` | production | `impl WorkspaceWindow::spawn_file_operation` |
| 8303 | `unreachable!` | production | `impl WorkspaceWindow::execute_spotlight_command` |
| 8538 | `unreachable!` | production | `impl WorkspaceWindow::maybe_dispatch_search` |

<a id="f0-budget"></a>

### Line budget

| Line kind | Lines | Share |
| --- | ---: | ---: |
| Blank | 840 | 3.3% |
| Comment | 3369 | 13.3% |
| Code | 21039 | 83.3% |
| Total | 25248 | 100% |

- Inside a top-level item (attributes and doc comments included): **25076** (99.3%)
- Outside every top-level item: **172** — 143 blank, 29 comment, 0 code

**`//` comments directly above an item** — 7 block(s). Only `///` becomes a doc
attribute, so the AST does not see these and a tool that moves the item will leave them
behind. They are the item's de-facto doc comment.

| Lines | Above | Comment |
|---|---|---|
| 158–161 | `CARET_REVEAL_PRECISE_FRAMES` | // Follow-up frames allowed for the pixel-accurate caret reveal that finishes an edit-driven scroll. |
| 169–173 | `EXTERNAL_EXISTENCE_POLL_INTERVAL` | // How often the managed Temporary-files workspace re-checks that its mirrors and their external |
| 175–178 | `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` | // The floor for the same check when it is triggered by the window becoming active. Activation is the |
| 183–188 | `SIDEBAR_RESIZE_GRAB_WIDTH` | // The sidebar's resize grab band. The visible affordance is the 1px sidebar border, but a 1px hit |
| 384–387 | `EDITOR_DRAG_AUTOSCROLL_BAND` | // Drag-selection edge autoscroll. The band is measured inward from the editor viewport edge: a |
| 391–393 | `EDITOR_LIST_OVERDRAW_PX` | // Roughly three editor rows on either side absorb wheel bursts without shaping an extra |
| 395–397 | `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | // Prepared rows are lightweight projection-derived data. Keeping more than the old 512-row |

<a id="f0-recs"></a>

### Refactoring recommendations

Ranked by how much of the file the problem covers, not by how easy it is to fix. Thresholds: file ≥ 2000 lines, impl ≥ 60 methods or ≥ 1500 lines, function ≥ 200 lines, nesting ≥ 6, branches ≥ 40, hub ≥ 3 callers, cluster ≥ 4 items.

1. **Extract from `impl WorkspaceWindow`.** 539 methods over 21251 lines (84.2% of the file) at 2349–23599. This single block is the largest thing in the file; splitting it is the whole refactor.

2. **The file is too big to navigate.** 25248 lines, 268 top-level items, 854 items in total. Every edit pays the cost of reading around it. The clusters and prefix regions below say where the seams are.

3. **`impl Render for EditorSurface::render` is 764 lines** (24162–24925) with 31 branches. Long and branchy: the body is doing several jobs at once.

4. **`impl WorkspaceWindow::render_settings_content` is 732 lines** (22655–23386) with 17 branches. Long and branchy: the body is doing several jobs at once.

5. **`impl WorkspaceWindow::render_tree` is 523 lines** (15868–16390) with 28 branches. Long and branchy: the body is doing several jobs at once.

6. **`impl WorkspaceWindow::render_flat_files` is 495 lines** (16392–16886) with 18 branches. Long and branchy: the body is doing several jobs at once.

7. **`impl WorkspaceWindow::render_spotlight` is 483 lines** (21567–22049) with 41 branches. Long and branchy: the body is doing several jobs at once.

8. **Nothing in this file is tested.** No `#[test]` item and no `#[cfg(test)]` module.

9. **3 non-private item(s) have no doc comment** — the surface the rest of the crate depends on is the part that most needs one. See [Documentation coverage](#f0-docs)

10. **`show_notice` is called from 38 places in this file.** It is an interface whether or not it looks like one — changing its signature touches all of them.

11. **`impl WorkspaceWindow::render_tree` nests 11 deep** (15868–16390). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

12. **`impl WorkspaceWindow::render_flat_files` nests 10 deep** (16392–16886). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

13. **`impl WorkspaceWindow::render_tabbar` nests 10 deep** (19406–19630). Past three levels the reader has to hold the surrounding conditions in their head to read one line.

14. **`impl WorkspaceWindow::apply_event` has 58 branches** (3371–3825). The number of paths through it is what a test has to cover.

15. **`impl WorkspaceWindow::on_key_down` has 53 branches** (5245–5556). The number of paths through it is what a test has to cover.

16. **`impl WorkspaceWindow::tick` has 44 branches** (2747–3066). The number of paths through it is what a test has to cover.

17. **7 name(s) are defined more than once in this file.** Every call-graph edge to them is ambiguous; they are also the first thing a reader stumbles on when searching for a name.

18. **Fewer than half of the documentable items are documented** (266 / 825). In a file this size the doc comment is the only thing that survives a move.

19. **31 private item(s) are referenced nowhere in this file** — dead code, or reached from another module. Worth a look either way.

20. **13 `.unwrap()`/`.expect()` call(s)** — each is a panic path the type system could have carried.

21. **3 panic-capable site(s)** (`panic!`, `assert*`, `unreachable!`).

<a id="f0-index"></a>

### Index A–Z

Every item, alphabetically. 854 rows.

<details><summary>Show</summary>

| Name | Kind | Lines | Len | Vis | Parent |
|---|---|---|---:|---|---|
| `ACTIVITY_RAIL_DRAG_THRESHOLD_PX` | const | 260–260 | 1 | — | — |
| `ACTIVITY_RAIL_INLINE_PLUGIN_MODES` | const | 349–349 | 1 | — | — |
| `ACTIVITY_RAIL_OVERFLOW_COLUMNS` | const | 351–356 | 6 | — | — |
| `ACTIVITY_RAIL_SYSTEM_DEFAULT_ORDER` | const | 261–267 | 7 | — | — |
| `AUTOSAVE_DELAY` | const | 154–154 | 1 | — | — |
| `ActivityRailDragState` | struct | 919–924 | 6 | — | — |
| `ActivityRailItem` | struct | 913–917 | 5 | — | — |
| `ActivityRailPluginEntry` | type alias | 358–363 | 6 | — | — |
| `ActivityRailSection` | enum | 907–911 | 5 | — | — |
| `BASE_REM_SIZE` | const | 451–451 | 1 | — | — |
| `CARET_BLINK` | const | 157–157 | 1 | — | — |
| `CARET_ENTER_SCROLL_FRAME` | const | 164–164 | 1 | — | — |
| `CARET_ENTER_SCROLL_FRAMES` | const | 163–163 | 1 | — | — |
| `CARET_REVEAL_PRECISE_FRAMES` | const | 162–162 | 1 | — | — |
| `CODE_COPY_CONFIRMATION_TTL` | const | 1911–1912 | 2 | — | — |
| `CODE_COPY_CONTROL_MIN_WIDTH` | const | 1914–1919 | 6 | — | — |
| `CodeCopyConfirmation` | struct | 1898–1909 | 12 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_BAND` | const | 388–388 | 1 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_MAX_STEP` | const | 389–389 | 1 | — | — |
| `EDITOR_DRAG_AUTOSCROLL_TICK` | const | 390–390 | 1 | — | — |
| `EDITOR_FONT_SIZE_MAX` | const | 458–458 | 1 | — | — |
| `EDITOR_FONT_SIZE_MIN` | const | 455–457 | 3 | — | — |
| `EDITOR_FONT_SIZE_STEP` | const | 453–454 | 2 | — | — |
| `EDITOR_LIST_OVERDRAW_PX` | const | 394–394 | 1 | — | — |
| `EDITOR_NUMBER_SHAPE_CACHE_LIMIT` | const | 400–400 | 1 | — | — |
| `EDITOR_PREPARED_BLOCK_CACHE_LIMIT` | const | 398–398 | 1 | — | — |
| `EDITOR_SCROLL_FALLBACK_ROW_HEIGHT` | const | 383–383 | 1 | — | — |
| `EDITOR_SCROLL_TWEEN_FRAME` | const | 432–432 | 1 | — | — |
| `EDITOR_SCROLL_TWEEN_FRAMES` | const | 422–431 | 10 | — | — |
| `EDITOR_SHAPED_LINE_CACHE_LIMIT` | const | 399–399 | 1 | — | — |
| `EDITOR_TABLE_METRICS_CACHE_LIMIT` | const | 401–403 | 3 | — | — |
| `EDITOR_TOOLBAR_CONTROL_GAP` | const | 279–279 | 1 | — | — |
| `EDITOR_TOOLBAR_HORIZONTAL_PADDING` | const | 268–268 | 1 | — | — |
| `EVENT_PUMP` | const | 153–153 | 1 | — | — |
| `EXTERNAL_EXISTENCE_ACTIVATION_FLOOR` | const | 179–179 | 1 | — | — |
| `EXTERNAL_EXISTENCE_POLL_INTERVAL` | const | 174–174 | 1 | — | — |
| `EditorBlockLayout` | struct | 1239–1250 | 12 | — | — |
| `EditorDragAutoscroll` | struct | 1287–1298 | 12 | — | — |
| `EditorFontMetricsCache` | struct | 1352–1358 | 7 | — | — |
| `EditorNumberShapeCache` | struct | 1411–1416 | 6 | — | — |
| `EditorNumberShapeCacheEntry` | struct | 1406–1409 | 4 | — | — |
| `EditorNumberShapeKey` | struct | 1399–1404 | 6 | — | — |
| `EditorPageTurn` | enum | 1879–1896 | 18 | — | — |
| `EditorPointerCellLayout` | struct | 1278–1285 | 8 | — | — |
| `EditorPointerRowLayout` | struct | 1261–1276 | 16 | — | — |
| `EditorPositionAuthority` | enum | 25211–25233 | 23 | — | — |
| `EditorPreparedBlockCache` | struct | 1374–1379 | 6 | — | — |
| `EditorPreparedBlockCacheEntry` | struct | 1369–1372 | 4 | — | — |
| `EditorPreparedBlockKey` | struct | 1360–1367 | 8 | — | — |
| `EditorScrollRequest` | struct | 1843–1877 | 35 | — | — |
| `EditorScrollbarFrameUnits` | struct | 25197–25209 | 13 | — | — |
| `EditorShapedLineCache` | struct | 1392–1397 | 6 | — | — |
| `EditorShapedLineCacheEntry` | struct | 1387–1390 | 4 | — | — |
| `EditorShapedLineKey` | struct | 1381–1385 | 5 | — | — |
| `EditorShapedLineLayout` | struct | 987–992 | 6 | — | — |
| `EditorSurface` | struct | 1696–1708 | 13 | — | — |
| `EditorTableMetrics` | struct | 1418–1423 | 6 | — | — |
| `EditorTableMetricsCache` | struct | 1431–1441 | 11 | — | — |
| `EditorTableMetricsEntry` | struct | 1425–1429 | 5 | — | — |
| `EditorTextLayout` | enum | 994–998 | 5 | — | — |
| `EditorTypographySignature` | struct | 1687–1694 | 8 | — | — |
| `ExpectedSelfRename` | struct | 695–700 | 6 | — | — |
| `FIND_BAR_ACTION_WIDTH` | const | 504–508 | 5 | — | — |
| `FIND_BAR_ALL_WIDTH` | const | 535–540 | 6 | — | — |
| `FIND_BAR_COLUMNS` | const | 511–533 | 23 | — | — |
| `FIND_BAR_CONTROL_SIZE` | const | 485–489 | 5 | — | — |
| `FIND_BAR_EDGE_INSET` | const | 475–476 | 2 | — | — |
| `FIND_BAR_FIELD_COLUMN` | const | 509–510 | 2 | — | — |
| `FIND_BAR_GAP` | const | 499–500 | 2 | — | — |
| `FIND_BAR_MIN_WIDTH` | const | 470–474 | 5 | — | — |
| `FIND_BAR_OPTIONS_WIDTH` | const | 492–498 | 7 | — | — |
| `FIND_BAR_OPTION_GAP` | const | 501–503 | 3 | — | — |
| `FIND_BAR_OPTION_SIZE` | const | 490–491 | 2 | — | — |
| `FIND_BAR_STANDARD_WIDTH` | const | 463–469 | 7 | — | — |
| `FIND_BAR_WIDEN_STRIP_WIDTH` | const | 477–484 | 8 | — | — |
| `FIND_COUNT_ALPHA` | const | 559–564 | 6 | — | — |
| `FIND_COUNT_EMPTY_ALPHA` | const | 565–565 | 1 | — | — |
| `FIND_COUNT_PENDING_LABEL` | const | 584–590 | 7 | — | — |
| `FIND_END_OF_MATCHES_NOTICE` | const | 577–582 | 6 | — | — |
| `FIND_EVENT_ALPHA` | const | 566–566 | 1 | — | — |
| `FIND_EVENT_FADE` | const | 552–557 | 6 | — | — |
| `FIND_EVENT_TTL` | const | 549–550 | 2 | — | — |
| `FIND_FIELD_FONT_BASE` | const | 459–461 | 3 | — | — |
| `FIND_MATCH_CORNER_RADIUS` | const | 601–606 | 6 | — | — |
| `FIND_MATCH_OUTLINE_WIDTH` | const | 596–600 | 5 | — | — |
| `FIND_NO_MORE_ABOVE` | const | 594–594 | 1 | — | — |
| `FIND_NO_MORE_BELOW` | const | 591–593 | 3 | — | — |
| `FIND_REGEX_METACHARACTERS` | const | 568–575 | 8 | — | — |
| `FIND_START_OF_MATCHES_NOTICE` | const | 583–583 | 1 | — | — |
| `FLAT_PREVIEW_CACHE_MAX` | const | 240–245 | 6 | — | — |
| `FLAT_PREVIEW_WINDOW_AHEAD` | const | 233–238 | 6 | — | — |
| `FLAT_PREVIEW_WINDOW_BACK` | const | 226–231 | 6 | — | — |
| `FLAT_ROW_PREVIEW_MAX_CHARS` | const | 217–224 | 8 | — | — |
| `FLAT_TWO_LINE_LINE_HEIGHT` | const | 247–248 | 2 | — | — |
| `FLAT_TWO_LINE_PREVIEW_SCALE` | const | 250–252 | 3 | — | — |
| `FileOperationKind` | enum | 935–953 | 19 | — | — |
| `FlatPreviewEntry` | struct | 655–667 | 13 | — | — |
| `FontSettingTarget` | enum | 823–829 | 7 | — | — |
| `GIT_CHANGES_REFRESH_INTERVAL` | const | 412–412 | 1 | — | — |
| `GIT_HISTORY_LIMIT` | const | 413–413 | 1 | — | — |
| `GIT_HISTORY_POPUP_GAP` | const | 382–382 | 1 | — | — |
| `GIT_STATUS_DELAY` | const | 411–411 | 1 | — | — |
| `GitRenameInFlight` | struct | 736–742 | 7 | — | — |
| `INDEX_HEALTH_RECHECK_DELAY` | const | 168–168 | 1 | — | — |
| `INLINE_TITLE_BOTTOM_PADDING` | const | 256–258 | 3 | — | — |
| `INLINE_TITLE_FONT_SCALE` | const | 254–254 | 1 | — | — |
| `INLINE_TITLE_ROW_HEIGHT` | const | 255–255 | 1 | — | — |
| `LIVE_VIEW_STATE_CAPTURE_INTERVAL` | const | 166–166 | 1 | — | — |
| `LinkDestination` | enum | 2332–2341 | 10 | — | — |
| `MAX_ACTIVITY_RAIL_PLUGIN_MODES` | const | 335–348 | 14 | — | — |
| `MINIMAP_AUTO_LINE_THRESHOLD` | const | 416–416 | 1 | — | — |
| `MINIMAP_DRAG_THRESHOLD_PX` | const | 419–419 | 1 | — | — |
| `MINIMAP_RETRY_DELAY` | const | 415–415 | 1 | — | — |
| `MINIMAP_UPDATE_DELAY` | const | 414–414 | 1 | — | — |
| `MINIMAP_WHEEL_LINE_PX` | const | 417–417 | 1 | — | — |
| `MINIMAP_WHEEL_SCROLL_MULTIPLIER` | const | 418–418 | 1 | — | — |
| `MinimapPointerGesture` | struct | 877–884 | 8 | — | — |
| `NORMAL_TOPBAR_HEIGHT` | const | 280–287 | 8 | — | — |
| `NavigationDisposition` | enum | 764–768 | 5 | — | — |
| `PAGE_SCROLL_HISTORY_LIMIT` | const | 448–450 | 3 | — | — |
| `PAGE_SCROLL_OVERLAP_LINES` | const | 433–447 | 15 | — | — |
| `PendingEditorBlockLayout` | struct | 1300–1312 | 13 | — | — |
| `PendingFileOperation` | struct | 975–979 | 5 | — | — |
| `PendingGitRenameDecision` | struct | 723–734 | 12 | — | — |
| `PendingReadAloudDocumentChange` | struct | 1835–1841 | 7 | — | — |
| `PendingRenamePreview` | struct | 702–721 | 20 | — | — |
| `PendingSpellSuggestion` | struct | 747–751 | 5 | — | — |
| `PendingTransformPreview` | struct | 1326–1332 | 7 | — | — |
| `PendingTtsAction` | enum | 1826–1833 | 8 | — | — |
| `PendingTtsConsent` | struct | 1820–1824 | 5 | — | — |
| `PendingVaultSwitch` | struct | 981–985 | 5 | — | — |
| `PluginCommandChoice` | struct | 1334–1338 | 5 | — | — |
| `PluginCommandPicker` | struct | 1340–1350 | 11 | — | — |
| `QueuedTtsRender` | struct | 1813–1818 | 6 | — | — |
| `RAIL_BUTTON_SIZE` | const | 316–321 | 6 | — | — |
| `RAIL_HORIZONTAL_PADDING` | const | 324–324 | 1 | — | — |
| `RAIL_ICON_SIZE` | const | 322–322 | 1 | — | — |
| `RAIL_ITEM_GAP` | const | 323–323 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_ALPHA` | const | 333–333 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_HEIGHT` | const | 332–332 | 1 | — | — |
| `RAIL_SECTION_DIVIDER_WIDTH` | const | 326–331 | 6 | — | — |
| `RenameEdit` | struct | 682–693 | 12 | — | — |
| `RenameSurface` | enum | 675–680 | 6 | — | — |
| `RenameWordClass` | enum | 25181–25186 | 6 | — | — |
| `ReplaceUndoReveal` | struct | 1921–1936 | 16 | — | — |
| `SCROLLBAR_INSET` | const | 180–180 | 1 | — | — |
| `SCROLLBAR_MIN_THUMB` | const | 182–182 | 1 | — | — |
| `SCROLLBAR_WIDTH` | const | 181–181 | 1 | — | — |
| `SCROLL_TO_TOP_FRAME` | const | 421–421 | 1 | — | — |
| `SCROLL_TO_TOP_FRAMES` | const | 420–420 | 1 | — | — |
| `SEARCH_DELAY` | const | 155–155 | 1 | — | — |
| `SEARCH_MIN_INDEXED_QUERY_CHARS` | const | 375–381 | 7 | — | — |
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
| `SPINNER_GLYPH_STEP` | const | 621–627 | 7 | — | — |
| `SPOTLIGHT_CONTENT_DELAY` | const | 156–156 | 1 | — | — |
| `STATUS_BAR_HEIGHT` | const | 309–314 | 6 | — | — |
| `ScrollbarDrag` | struct | 871–875 | 5 | — | — |
| `ScrollbarKind` | enum | 861–869 | 9 | — | — |
| `SettingsSection` | enum | 770–780 | 11 | — | — |
| `SidebarFileView` | enum | 886–890 | 5 | — | — |
| `SidebarFilterState` | type alias | 926–933 | 8 | — | — |
| `SidebarPanelMode` | enum | 892–897 | 6 | — | — |
| `SpellSuggestionMenu` | struct | 753–762 | 10 | — | — |
| `TABBAR_HEIGHT` | const | 307–307 | 1 | — | — |
| `TABLE_CELL_PADDING_X` | const | 404–405 | 2 | — | — |
| `TABLE_CELL_RULE_WIDTH` | const | 406–407 | 2 | — | — |
| `TABLE_ROW_EDGE_WIDTH` | const | 408–409 | 2 | — | — |
| `TAB_LABEL_TINT_ALPHA` | const | 639–646 | 8 | — | — |
| `TAB_LABEL_TINT_ALPHA_ACTIVE` | const | 647–647 | 1 | — | — |
| `TOOLTIP_PREVIEW_LINE_CHARS` | const | 608–613 | 6 | — | — |
| `TOPBAR_CONTROL_HEIGHT` | const | 277–277 | 1 | — | — |
| `TOPBAR_CONTROL_WIDTH` | const | 269–276 | 8 | — | — |
| `TOPBAR_ICON_SIZE` | const | 278–278 | 1 | — | — |
| `TOP_CHROME_COLLAPSED_WIDTH` | const | 368–373 | 6 | — | — |
| `TRANSFORM_PREVIEW_OVERDRAW_PX` | const | 410–410 | 1 | — | — |
| `TREE_DRAG_THRESHOLD_PX` | const | 259–259 | 1 | — | — |
| `TREE_LABEL_OPTIONS` | const | 629–637 | 9 | — | — |
| `TreeDragState` | struct | 899–905 | 7 | — | — |
| `TreeProjectionCache` | struct | 1804–1811 | 8 | — | — |
| `UI_ZOOM_STEP` | const | 452–452 | 1 | — | — |
| `WINDOWS_CAPTION_BUTTON_WIDTH` | const | 288–295 | 8 | — | — |
| `WINDOWS_FLOATING_CAPTION_HEIGHT` | const | 296–302 | 7 | — | — |
| `WorkspaceWindow` | struct | 1938–2330 | 393 | pub | — |
| `_` | const | 542–547 | 6 | — | — |
| `accept_search_suggestion` | method | 7810–7824 | 15 | — | `impl WorkspaceWindow` |
| `activate_global_search` | method | 13772–13795 | 24 | — | `impl WorkspaceWindow` |
| `activate_outline_heading` | method | 17756–17793 | 38 | — | `impl WorkspaceWindow` |
| `activate_search_result_row` | method | 18674–18693 | 20 | — | `impl WorkspaceWindow` |
| `activate_search_selection` | method | 8320–8432 | 113 | — | `impl WorkspaceWindow` |
| `activate_tab_flow` | method | 4715–4746 | 32 | — | `impl WorkspaceWindow` |
| `active_caret_is_far_offscreen` | method | 5700–5739 | 40 | — | `impl WorkspaceWindow` |
| `active_caret_popup_anchor` | method | 8947–8961 | 15 | — | `impl WorkspaceWindow` |
| `active_document_file_name` | method | 3361–3369 | 9 | — | `impl WorkspaceWindow` |
| `active_filter_target` | method | 7166–7175 | 10 | — | `impl WorkspaceWindow` |
| `activity_rail_insertion_line_for` | method | 16927–16931 | 5 | — | `impl WorkspaceWindow` |
| `adjust_font_size` | method | 22332–22350 | 19 | — | `impl WorkspaceWindow` |
| `advance_pending_file_operation` | method | 6455–6469 | 15 | — | `impl WorkspaceWindow` |
| `advance_pending_vault_switch` | method | 12088–12102 | 15 | — | `impl WorkspaceWindow` |
| `animate_editor_scroll_to_progress` | method | 13568–13625 | 58 | — | `impl WorkspaceWindow` |
| `animate_far_offscreen_enter_to_caret` | method | 5741–5785 | 45 | — | `impl WorkspaceWindow` |
| `apply_deferred_session_dirty` | method | 15285–15300 | 16 | — | `impl WorkspaceWindow` |
| `apply_editor_font_preset` | method | 22369–22379 | 11 | — | `impl WorkspaceWindow` |
| `apply_event` | method | 3371–3825 | 455 | — | `impl WorkspaceWindow` |
| `apply_find_replacement` | method | 9474–9576 | 103 | — | `impl WorkspaceWindow` |
| `apply_find_result` | method | 9765–9827 | 63 | — | `impl WorkspaceWindow` |
| `apply_markdown_code_block` | method | 14028–14055 | 28 | — | `impl WorkspaceWindow` |
| `apply_markdown_heading` | method | 14004–14026 | 23 | — | `impl WorkspaceWindow` |
| `apply_markdown_separator` | method | 13977–14002 | 26 | — | `impl WorkspaceWindow` |
| `apply_markdown_wrap` | method | 13953–13975 | 23 | — | `impl WorkspaceWindow` |
| `apply_minimap_result` | method | 10348–10370 | 23 | — | `impl WorkspaceWindow` |
| `apply_pending_search_jump` | method | 8434–8483 | 50 | — | `impl WorkspaceWindow` |
| `apply_reconciled_vault` | method | 3827–3899 | 73 | — | `impl WorkspaceWindow` |
| `apply_save_result` | method | 11715–11993 | 279 | — | `impl WorkspaceWindow` |
| `apply_scrollbar_progress` | method | 13492–13566 | 75 | — | `impl WorkspaceWindow` |
| `apply_search_highlight_result` | method | 8803–8830 | 28 | — | `impl WorkspaceWindow` |
| `apply_search_input_history` | method | 7536–7546 | 11 | — | `impl WorkspaceWindow` |
| `apply_search_result` | method | 8616–8754 | 139 | — | `impl WorkspaceWindow` |
| `apply_selected_spell_suggestion` | method | 9104–9122 | 19 | — | `impl WorkspaceWindow` |
| `apply_spell_popup_result` | method | 9048–9102 | 55 | — | `impl WorkspaceWindow` |
| `apply_spell_suggestion_result` | method | 9039–9046 | 8 | — | `impl WorkspaceWindow` |
| `apply_spellcheck_result` | method | 8904–8945 | 42 | — | `impl WorkspaceWindow` |
| `arm_pending_rename_preview` | method | 6483–6502 | 20 | — | `impl WorkspaceWindow` |
| `arm_scrollbar_drag` | method | 13461–13490 | 30 | — | `impl WorkspaceWindow` |
| `async_channel::{Receiver, Sender}` | use | 83–83 | 1 | — | `async_channel` |
| `begin_activity_rail_drag` | method | 16933–16939 | 7 | — | `impl WorkspaceWindow` |
| `begin_editor_click_selection` | method | 5064–5101 | 38 | — | `impl WorkspaceWindow` |
| `begin_editor_selection` | method | 5023–5062 | 40 | — | `impl WorkspaceWindow` |
| `begin_external_remove_export` | method | 15760–15770 | 11 | — | `impl WorkspaceWindow` |
| `begin_file_operation` | method | 6380–6453 | 74 | — | `impl WorkspaceWindow` |
| `begin_filter_pointer` | method | 7262–7303 | 42 | — | `impl WorkspaceWindow` |
| `begin_find_field_pointer` | method | 20416–20445 | 30 | — | `impl WorkspaceWindow` |
| `begin_minimap_gesture` | method | 11468–11522 | 55 | — | `impl WorkspaceWindow` |
| `begin_move` | method | 6619–6632 | 14 | — | `impl WorkspaceWindow` |
| `begin_open_vault` | method | 12192–12205 | 14 | — | `impl WorkspaceWindow` |
| `begin_rename_on` | method | 6005–6044 | 40 | — | `impl WorkspaceWindow` |
| `begin_rename_selected` | method | 5987–6003 | 17 | — | `impl WorkspaceWindow` |
| `begin_right_pane_resize` | method | 12928–12936 | 9 | — | `impl WorkspaceWindow` |
| `begin_scrollbar_drag` | method | 13405–13427 | 23 | — | `impl WorkspaceWindow` |
| `begin_search_input_pointer` | method | 7061–7102 | 42 | — | `impl WorkspaceWindow` |
| `begin_sidebar_resize` | method | 12828–12831 | 4 | — | `impl WorkspaceWindow` |
| `begin_trash` | method | 6674–6695 | 22 | — | `impl WorkspaceWindow` |
| `begin_tree_drag_candidate` | method | 12444–12456 | 13 | — | `impl WorkspaceWindow` |
| `block` | method | 1253–1255 | 3 | — | `impl EditorBlockLayout` |
| `bounds` | method | 1015–1022 | 8 | — | `impl EditorTextLayout` |
| `bounds_for_range` | method | 23985–24081 | 97 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `cancel_editor_scroll_tween` | method | 10781–10792 | 12 | — | `impl WorkspaceWindow` |
| `cancel_pending_caret_reveal` | method | 5691–5698 | 8 | — | `impl WorkspaceWindow` |
| `cancel_pending_file_operation_for` | method | 6471–6481 | 11 | — | `impl WorkspaceWindow` |
| `cancel_pending_vault_switch_for` | method | 12104–12114 | 11 | — | `impl WorkspaceWindow` |
| `caption` | mod | 304–304 | 1 | — | — |
| `caption::*` | use | 305–305 | 1 | — | `caption` |
| `capture_active_view_state` | method | 4788–4819 | 32 | — | `impl WorkspaceWindow` |
| `capture_edit_scroll_anchor` | method | 5631–5648 | 18 | — | `impl WorkspaceWindow` |
| `capture_live_view_state_if_changed` | method | 4821–4874 | 54 | — | `impl WorkspaceWindow` |
| `capture_sidebar_view_state_if_changed` | method | 15596–15608 | 13 | — | `impl WorkspaceWindow` |
| `capture_sidebar_view_state_model` | method | 15549–15594 | 46 | — | `impl WorkspaceWindow` |
| `caret_offset_after_edit` | method | 9418–9423 | 6 | — | `impl WorkspaceWindow` |
| `caret_position_for_index` | method | 1061–1076 | 16 | — | `impl EditorTextLayout` |
| `centre_editor_list_on_top` | method | 10691–10705 | 15 | — | `impl WorkspaceWindow` |
| `centre_outline_row` | method | 17574–17591 | 18 | — | `impl WorkspaceWindow` |
| `centred_scroll_row_offset` | method | 10664–10689 | 26 | — | `impl WorkspaceWindow` |
| `character_index_for_point` | method | 24083–24146 | 64 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `chrome_helpers` | mod | 365–365 | 1 | — | — |
| `chrome_helpers::*` | use | 366–366 | 1 | — | `chrome_helpers` |
| `clear_filter` | method | 7364–7371 | 8 | — | `impl WorkspaceWindow` |
| `clear_find_results` | method | 9853–9866 | 14 | — | `impl WorkspaceWindow` |
| `clear_search_highlights` | method | 9200–9209 | 10 | — | `impl WorkspaceWindow` |
| `clear_spellcheck_pass` | method | 8832–8840 | 9 | — | `impl WorkspaceWindow` |
| `close_find_in_file` | method | 9243–9253 | 11 | — | `impl WorkspaceWindow` |
| `close_pending_tabs_for_document` | method | 14645–14666 | 22 | — | `impl WorkspaceWindow` |
| `close_settings` | method | 12820–12826 | 7 | — | `impl WorkspaceWindow` |
| `close_spotlight` | method | 7762–7781 | 20 | — | `impl WorkspaceWindow` |
| `close_tab` | method | 14905–14933 | 29 | — | `impl WorkspaceWindow` |
| `close_vault_switcher` | method | 12758–12767 | 10 | — | `impl WorkspaceWindow` |
| `collapse_tree_button` | method | 17949–18011 | 63 | — | `impl WorkspaceWindow` |
| `commit_rename` | method | 6284–6378 | 95 | — | `impl WorkspaceWindow` |
| `compact_lru_if_needed` | method | 1523–1529 | 7 | — | `impl EditorPreparedBlockCache` |
| `compact_lru_if_needed` | method | 1592–1598 | 7 | — | `impl EditorShapedLineCache` |
| `compact_lru_if_needed` | method | 1661–1667 | 7 | — | `impl EditorNumberShapeCache` |
| `confirm_code_copy` | method | 3080–3113 | 34 | — | `impl WorkspaceWindow` |
| `confirm_external_close_save` | method | 15772–15866 | 95 | — | `impl WorkspaceWindow` |
| `context_create_parent` | method | 14715–14723 | 9 | — | `impl WorkspaceWindow` |
| `copy_editor_selection` | method | 14107–14124 | 18 | — | `impl WorkspaceWindow` |
| `copy_filter_selection` | method | 7424–7430 | 7 | — | `impl WorkspaceWindow` |
| `copy_find_selection` | method | 9649–9656 | 8 | — | `impl WorkspaceWindow` |
| `copy_rename_selection` | method | 6170–6179 | 10 | — | `impl WorkspaceWindow` |
| `copy_search_input_selection` | method | 14215–14221 | 7 | — | `impl WorkspaceWindow` |
| `copy_vault_switcher_selection` | method | 14167–14173 | 7 | — | `impl WorkspaceWindow` |
| `crate::platform::media_session::{MediaSession, MediaSession…` | use | 1–3 | 3 | — | `crate::platform::media_session` |
| `crate::{app_events::AppEvent, bootstrap::{self, WorkspaceIn…` | use | 4–82 | 79 | — | `crate::{app_events::AppEvent, bootstrap::{self, WorkspaceInit}, commands::*, find_in_file::{FindRequest, FindResult, FindWorker, replacement_edits}, font_catalog::{FontCatalogWorker, with_recommended_fonts}, git::{GitRepoState, GitRequest, GitResult, GitWorker}, inline_image::{InlineImageCache, InlineImageOwner, InlineImageRequest, InlineImageState, InlineImageWorker, supported_data_image_target}, minimap::{MinimapRequest, MinimapSnapshot, MinimapWorker}, models::{ActiveGitFileStatus, AppModel, EditScrollAnchor, EditorViewState, FindBarWidth, FindField, FindOptions, FindRevealAnchor, FindState, GitUiState, HistoricalPreview, PendingGitCommit, PendingSearchJump, SPOTLIGHT_FIELD_ANCHOR, SearchMode, SearchResultRow, SearchResultRowKind, SearchState, TabId, VaultModel, WorkspaceBlockTarget, spotlight_results_surface_height}, platform::paths::{move_prompt_options, plugin_prompt_options, theme_prompt_options, vault_prompt_options}, plugins::{PluginCatalog, PluginRunRequest, PluginRunResult, PluginStore, PluginWorker, TransformInvocation, TransformPlan, read_aloud::{BufferItemState, PlaybackStatus, READ_ALOUD_BASE_PREFETCH_AHEAD, READ_ALOUD_SLOW_PREFETCH_AHEAD, ReadAloudRecorder, ReadAloudState, ReadAloudWorker, RecordingRequest, RecordingState, RecordingStatus, SpeakEventKind, SpeakRequest, SpeechBackend}, tts_host::{self, PluginTtsBackend}}, render_telemetry::{self, Counter, Stage}, rich_clipboard, search_highlight::{SearchHighlightRequest, SearchHighlightResult, SearchHighlightWorker}, spellcheck::{SpellSuggestionRequest, SpellSuggestionResult, SpellcheckRequest, SpellcheckResult, SpellcheckWorker}, spotlight::{commands::{SpotlightCommandAction, SpotlightCommandMatch}, frecency, model::{SpotlightItem, SpotlightScope, SpotlightScopeKind}}, theme, ui::{conflict_banner::CONFLICT_COPY, editor::{EDITOR_BLANK_LINE_HEIGHT, EDITOR_BOTTOM_PADDING, EDITOR_FALLBACK_CH_EM, EDITOR_HIDDEN_LINE_HEIGHT, EDITOR_HORIZONTAL_PADDING, EDITOR_READABLE_COLUMNS, EDITOR_TOP_PADDING, readable_content_width}, editor_block, file_tree::{VisibleTreeRow, flat_files_with_manual_order, matching_rows_with_manual_order, move_manual_path_before, ordered_flat_file_paths, ordered_paths, visible_rows_with_manual_order}, filter_field::{FilterField, FilterTarget}, icons, quick_open::{MAX_VISIBLE_RESULTS, MODAL_WIDTH}, right_pane::{self, RightPaneContent}, search_panel::{SEARCH_INPUT_HEIGHT, SEARCH_RESULT_HEIGHT, result_file_name, search_preview_excerpt, single_line_snippet, snippet_highlights}, shell::{ACCENT, ACTIVE_SEARCH_MATCH_BG, BG_CODE, BG_EDITOR, BG_HOVER, BG_ROOT, BG_SELECTED, BG_SIDEBAR, BG_TAB, BG_TAB_ACTIVE, BG_TAB_BAR, BG_TAB_INACTIVE, BORDER, CODE, EDITOR_SELECTION_BG, ERROR, ICON, ICON_MUTED, LINK, READ_ALOUD_LINE_BG, SCROLLBAR_THUMB, SEARCH_MATCH_BG, SEARCH_MATCH_OUTLINE, SUCCESS, TEXT, TEXT_CHROME, TEXT_MUTED, UI_FONT_FAMILY, WARNING}, sidebar::{FLAT_TWO_LINE_ROW_HEIGHT, SIDEBAR_TOOLBAR_HEIGHT, TREE_ROW_HEIGHT}, status_bar::save_label, tab_bar` |
| `current_editor_top_source_line` | method | 11626–11639 | 14 | — | `impl WorkspaceWindow` |
| `current_search_len` | method | 7733–7739 | 7 | — | `impl WorkspaceWindow` |
| `cut_editor_selection` | method | 14126–14154 | 29 | — | `impl WorkspaceWindow` |
| `cut_filter_selection` | method | 7432–7439 | 8 | — | `impl WorkspaceWindow` |
| `cut_find_selection` | method | 9658–9670 | 13 | — | `impl WorkspaceWindow` |
| `cut_rename_selection` | method | 6181–6191 | 11 | — | `impl WorkspaceWindow` |
| `cut_search_input_selection` | method | 14223–14229 | 7 | — | `impl WorkspaceWindow` |
| `cut_vault_switcher_selection` | method | 14175–14185 | 11 | — | `impl WorkspaceWindow` |
| `cycle_tab` | method | 14683–14697 | 15 | — | `impl WorkspaceWindow` |
| `default_rename_stem` | method | 6214–6250 | 37 | — | `impl WorkspaceWindow` |
| `delete_filter_text` | method | 7356–7362 | 7 | — | `impl WorkspaceWindow` |
| `delete_search_input_text` | method | 7601–7619 | 19 | — | `impl WorkspaceWindow` |
| `detach_removed_external_document` | method | 15635–15671 | 37 | — | `impl WorkspaceWindow` |
| `disable_sidebar_follow_for_manual_scroll` | method | 15256–15283 | 28 | — | `impl WorkspaceWindow` |
| `display_name_for_path` | method | 7958–7962 | 5 | — | `impl WorkspaceWindow` |
| `display_name_for_search_path` | method | 7977–7982 | 6 | — | `impl WorkspaceWindow` |
| `display_path_item_detail` | method | 7984–7994 | 11 | — | `impl WorkspaceWindow` |
| `document_id_for_relative_path` | method | 15610–15617 | 8 | — | `impl WorkspaceWindow` |
| `document_language_for_path` | method | 7964–7975 | 12 | — | `impl WorkspaceWindow` |
| `drain_media_session_events` | method | 3262–3300 | 39 | — | `impl WorkspaceWindow` |
| `drain_open_requests` | method | 3131–3158 | 28 | — | `impl WorkspaceWindow` |
| `drop` | method | 23602–23629 | 28 | — | `impl Drop for WorkspaceWindow` |
| `edit_history` | method | 14412–14462 | 51 | — | `impl WorkspaceWindow` |
| `editor_accepts_platform_input` | method | 5558–5576 | 19 | — | `impl WorkspaceWindow` |
| `editor_block_for_offset` | method | 10751–10772 | 22 | — | `impl WorkspaceWindow` |
| `editor_block_line_height` | method | 12982–12994 | 13 | — | `impl WorkspaceWindow` |
| `editor_block_line_metric` | method | 12996–13007 | 12 | — | `impl WorkspaceWindow` |
| `editor_drag_autoscroll_velocity` | method | 5132–5141 | 10 | — | `impl WorkspaceWindow` |
| `editor_focus_mode_active` | method | 19662–19666 | 5 | — | `impl WorkspaceWindow` |
| `editor_is_historical_preview` | method | 11586–11595 | 10 | — | `impl WorkspaceWindow` |
| `editor_is_read_only` | method | 10293–10304 | 12 | — | `impl WorkspaceWindow` |
| `editor_measured_row_height` | method | 11078–11099 | 22 | — | `impl WorkspaceWindow` |
| `editor_page_anchor_is_current` | method | 11284–11293 | 10 | — | `impl WorkspaceWindow` |
| `editor_page_base_line` | method | 11266–11282 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_controls_enabled` | method | 11391–11413 | 23 | — | `impl WorkspaceWindow` |
| `editor_page_down_target` | method | 11199–11225 | 27 | — | `impl WorkspaceWindow` |
| `editor_page_history_is_stale` | method | 11360–11370 | 11 | — | `impl WorkspaceWindow` |
| `editor_page_math` | mod | 618–618 | 1 | — | — |
| `editor_page_math::*` | use | 619–619 | 1 | — | `editor_page_math` |
| `editor_page_metric_row_height` | method | 11059–11076 | 18 | — | `impl WorkspaceWindow` |
| `editor_page_metric_target` | method | 11227–11264 | 38 | — | `impl WorkspaceWindow` |
| `editor_page_overlap_px` | method | 11101–11104 | 4 | — | `impl WorkspaceWindow` |
| `editor_page_path` | method | 11116–11146 | 31 | — | `impl WorkspaceWindow` |
| `editor_page_remembered_target` | method | 11295–11311 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_row_height` | method | 11041–11057 | 17 | — | `impl WorkspaceWindow` |
| `editor_page_step_px` | method | 11106–11114 | 9 | — | `impl WorkspaceWindow` |
| `editor_page_target` | method | 11161–11197 | 37 | — | `impl WorkspaceWindow` |
| `editor_pointer` | mod | 25172–25172 | 1 | — | — |
| `editor_pointer::*` | use | 25173–25173 | 1 | — | `editor_pointer` |
| `editor_pointer_rows_are_current` | method | 11148–11159 | 12 | — | `impl WorkspaceWindow` |
| `editor_position_authority` | method | 13020–13027 | 8 | — | `impl WorkspaceWindow` |
| `editor_render` | mod | 24158–24158 | 1 | — | — |
| `editor_render::*` | use | 24159–24159 | 1 | — | `editor_render` |
| `editor_row_offset_in_block` | method | 10707–10749 | 43 | — | `impl WorkspaceWindow` |
| `editor_scroll` | mod | 25188–25188 | 1 | — | — |
| `editor_scroll::*` | use | 25189–25189 | 1 | — | `editor_scroll` |
| `editor_scroll_owned_by_hand` | method | 13009–13018 | 10 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_observed_units` | method | 13093–13172 | 80 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_row_height` | method | 12970–12980 | 11 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_target_offset` | method | 13174–13256 | 83 | — | `impl WorkspaceWindow` |
| `editor_scrollbar_units` | method | 13029–13091 | 63 | — | `impl WorkspaceWindow` |
| `editor_shaping` | mod | 1258–1258 | 1 | — | — |
| `editor_shaping::*` | use | 1259–1259 | 1 | — | `editor_shaping` |
| `editor_source_line_is_on_screen` | method | 10013–10034 | 22 | — | `impl WorkspaceWindow` |
| `editor_text_metrics` | method | 1764–1801 | 38 | — | `impl EditorSurface` |
| `end_editor_selection` | method | 5127–5130 | 4 | — | `impl WorkspaceWindow` |
| `end_filter_drag` | method | 7329–7331 | 3 | — | `impl WorkspaceWindow` |
| `end_right_pane_resize` | method | 12960–12968 | 9 | — | `impl WorkspaceWindow` |
| `end_scrollbar_drag` | method | 13658–13669 | 12 | — | `impl WorkspaceWindow` |
| `end_search_input_drag` | method | 7135–7137 | 3 | — | `impl WorkspaceWindow` |
| `end_sidebar_resize` | method | 12859–12866 | 8 | — | `impl WorkspaceWindow` |
| `ensure_active_caret_visible` | method | 5787–5797 | 11 | — | `impl WorkspaceWindow` |
| `ensure_active_caret_visible_after_edit` | method | 5799–5807 | 9 | — | `impl WorkspaceWindow` |
| `ensure_manual_flat_file_order_seeded` | method | 12233–12253 | 21 | — | `impl WorkspaceWindow` |
| `ensure_manual_tree_order_seeded` | method | 12211–12231 | 21 | — | `impl WorkspaceWindow` |
| `ensure_note_loaded` | method | 4607–4642 | 36 | — | `impl WorkspaceWindow` |
| `enter_current_file_spotlight_scope` | method | 8239–8267 | 29 | — | `impl WorkspaceWindow` |
| `enter_sidebar_file_view` | method | 12663–12687 | 25 | — | `impl WorkspaceWindow` |
| `enter_spotlight_scope` | method | 8229–8237 | 9 | — | `impl WorkspaceWindow` |
| `execute_spotlight_command` | method | 8280–8318 | 39 | — | `impl WorkspaceWindow` |
| `expand_tree_ancestors_for_file` | method | 15207–15232 | 26 | — | `impl WorkspaceWindow` |
| `expected_search_index_files` | method | 4338–4375 | 38 | — | `impl WorkspaceWindow` |
| `extend_editor_selection` | method | 5103–5125 | 23 | — | `impl WorkspaceWindow` |
| `extend_editor_selection_to_pointer` | method | 5224–5243 | 20 | — | `impl WorkspaceWindow` |
| `external_display_name_for_path` | method | 7950–7956 | 7 | — | `impl WorkspaceWindow` |
| `external_entry_statuses` | method | 7877–7913 | 37 | — | `impl WorkspaceWindow` |
| `external_flat` | mod | 652–652 | 1 | — | — |
| `external_flat::*` | use | 653–653 | 1 | — | `external_flat` |
| `file_id_for_document` | method | 3210–3216 | 7 | — | `impl WorkspaceWindow` |
| `filter_accepts_platform_input` | method | 7177–7179 | 3 | — | `impl WorkspaceWindow` |
| `filter_bounds_for` | method | 7193–7196 | 4 | — | `impl WorkspaceWindow` |
| `filter_field` | method | 7151–7157 | 7 | — | `impl WorkspaceWindow` |
| `filter_field_mut` | method | 7159–7164 | 6 | — | `impl WorkspaceWindow` |
| `filter_utf16_for_point` | method | 7198–7232 | 35 | — | `impl WorkspaceWindow` |
| `find_accepts_platform_input` | method | 9578–9582 | 5 | — | `impl WorkspaceWindow` |
| `find_field_text` | method | 20372–20378 | 7 | — | `impl WorkspaceWindow` |
| `find_helpers` | mod | 25169–25169 | 1 | — | — |
| `find_helpers::*` | use | 25170–25170 | 1 | — | `find_helpers` |
| `find_input_byte_for_point` | method | 20380–20414 | 35 | — | `impl WorkspaceWindow` |
| `find_match_set_is_live` | method | 9606–9616 | 11 | — | `impl WorkspaceWindow` |
| `find_match_set_is_live_for` | method | 9584–9604 | 21 | — | `impl WorkspaceWindow` |
| `find_query_mutated` | method | 9255–9268 | 14 | — | `impl WorkspaceWindow` |
| `find_replacement_edits` | method | 9449–9472 | 24 | — | `impl WorkspaceWindow` |
| `finish_activity_rail_gesture` | method | 16959–16985 | 27 | — | `impl WorkspaceWindow` |
| `finish_ime_composition` | method | 5578–5585 | 8 | — | `impl WorkspaceWindow` |
| `finish_minimap_gesture` | method | 11570–11584 | 15 | — | `impl WorkspaceWindow` |
| `finish_move_destination` | method | 6634–6672 | 39 | — | `impl WorkspaceWindow` |
| `finish_scroll_editor_to_top` | method | 20049–20069 | 21 | — | `impl WorkspaceWindow` |
| `finish_tree_drag` | method | 12476–12576 | 101 | — | `impl WorkspaceWindow` |
| `flat_row_height` | method | 15415–15428 | 14 | — | `impl WorkspaceWindow` |
| `fmt` | mod | 649–649 | 1 | — | — |
| `fmt::*` | use | 650–650 | 1 | — | `fmt` |
| `focus_editor_body_start` | method | 6252–6282 | 31 | — | `impl WorkspaceWindow` |
| `focus_filter` | method | 7234–7249 | 16 | — | `impl WorkspaceWindow` |
| `focus_find_field` | method | 20356–20370 | 15 | — | `impl WorkspaceWindow` |
| `focus_handle` | method | 24150–24152 | 3 | — | `impl Focusable for WorkspaceWindow` |
| `font_family_for_target` | method | 22323–22330 | 8 | — | `impl WorkspaceWindow` |
| `formatting_targets_editor` | method | 13918–13926 | 9 | — | `impl WorkspaceWindow` |
| `from_preference` | method | 809–820 | 12 | — | `impl SettingsSection` |
| `get` | method | 1444–1456 | 13 | — | `impl EditorTableMetricsCache` |
| `get_or_insert_with` | method | 1483–1521 | 39 | — | `impl EditorPreparedBlockCache` |
| `get_or_insert_with` | method | 1555–1590 | 36 | — | `impl EditorShapedLineCache` |
| `get_or_insert_with` | method | 1624–1659 | 36 | — | `impl EditorNumberShapeCache` |
| `git` | mod | 2345–2345 | 1 | — | — |
| `gpui::{AnyElement, AnyWindowHandle, App, AppContext, Border…` | use | 84–93 | 10 | — | `gpui::{AnyElement, AnyWindowHandle, App, AppContext, BorderStyle, Bounds, ClipboardItem, Context, Corners, CursorStyle, DefiniteLength, Edges, ElementInputHandler, Entity, EntityInputHandler, FocusHandle, Focusable, FontWeight, HighlightStyle, Hsla, KeyDownEvent, ListAlignment, ListOffset, ListScrollEvent, ListState, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render, Rgba, ScrollWheelEvent, ShapedLine, SharedString, StatefulInteractiveElement, StyledText, TextAlign, TextLayout, TextRun, Timer, UTF16Selection, WeakEntity, Window, WindowControlArea, canvas, div, fill, font, img, list, outline, prelude` |
| `handle_external_deltas` | method | 4030–4123 | 94 | — | `impl WorkspaceWindow` |
| `handle_filter_key` | method | 7373–7422 | 50 | — | `impl WorkspaceWindow` |
| `handle_find_key` | method | 9270–9325 | 56 | — | `impl WorkspaceWindow` |
| `handle_global_search_key` | method | 6738–6808 | 71 | — | `impl WorkspaceWindow` |
| `handle_rename_key` | method | 6046–6168 | 123 | — | `impl WorkspaceWindow` |
| `handle_search_key` | method | 6725–6736 | 12 | — | `impl WorkspaceWindow` |
| `handle_spell_suggestion_key` | method | 9165–9198 | 34 | — | `impl WorkspaceWindow` |
| `handle_spotlight_key` | method | 7621–7731 | 111 | — | `impl WorkspaceWindow` |
| `handle_vault_switcher_key` | method | 6894–6988 | 95 | — | `impl WorkspaceWindow` |
| `history_button` | method | 19831–19859 | 29 | — | `impl WorkspaceWindow` |
| `impl Drop for WorkspaceWindow` | trait impl | 23601–23630 | 30 | — | — |
| `impl EditorBlockLayout` | impl | 1252–1256 | 5 | — | — |
| `impl EditorNumberShapeCache` | impl | 1618–1685 | 68 | — | — |
| `impl EditorPreparedBlockCache` | impl | 1477–1547 | 71 | — | — |
| `impl EditorShapedLineCache` | impl | 1549–1616 | 68 | — | — |
| `impl EditorSurface` | impl | 1710–1802 | 93 | — | — |
| `impl EditorTableMetricsCache` | impl | 1443–1475 | 33 | — | — |
| `impl EditorTextLayout` | impl | 1000–1237 | 238 | — | — |
| `impl EntityInputHandler for WorkspaceWindow` | trait impl | 23632–24147 | 516 | — | — |
| `impl FileOperationKind` | impl | 955–973 | 19 | — | — |
| `impl Focusable for WorkspaceWindow` | trait impl | 24149–24153 | 5 | — | — |
| `impl FontSettingTarget` | impl | 831–840 | 10 | — | — |
| `impl PendingEditorBlockLayout` | impl | 1314–1324 | 11 | — | — |
| `impl Render for EditorSurface` | trait impl | 24161–24926 | 766 | — | — |
| `impl Render for WorkspaceWindow` | trait impl | 24928–25167 | 240 | — | — |
| `impl SettingsSection` | impl | 782–821 | 40 | — | — |
| `impl WorkspaceWindow` | impl | 2349–23599 | 21251 | — | — |
| `index_for_position` | method | 1216–1236 | 21 | — | `impl EditorTextLayout` |
| `inkvault_core::{DocumentId, FileId, Revision, SourceOffset,…` | use | 94–136 | 43 | — | `inkvault_core::{DocumentId, FileId, Revision, SourceOffset, Utf16Offset, VaultRelativePath, display_map::{CodeBlockPart, DisplayMap, MarkdownTableAlignment, MarkdownTableColumns, MarkdownTableRowKind, VisualBlock, distribute_table_column_widths, inline_reveal_spans_at, visible_byte_to_source}, document::{CoordinateMapper, Document, EditOutcome, EditorAdapter, SourceTextEdit, encode_utf8, load_note_file}, external_workspace::{DocumentLanguage, ExternalEntry, ExternalFileStatus, ExternalWorkspaceSession, create_unsourced_mirror_entry, discard_external_entry, display_name_from_source, export_external_entry, export_external_entry_to, external_workspace_root, prepare_external_workspace, remove_external_entry_if_safe, reobserve_external_existence, save_external_session}, links::{LinkResolution, external_link_at, internal_link_at, resolve_wikilink}, markdown::{OutlineHeading, active_outline_index, source_line_index_at}, quick_open::{PathItem, PathItemKind}, save::{ConflictObservation, ConflictToken, ContentFingerprint, SaveBase, SaveFailure, SaveIntent, SaveRequest, SaveResult, SaveState, SaveWorker, worker::write_copy_atomic}, session::{AppSettings, DEFAULT_CODE_FONT_FAMILY, DEFAULT_EDITOR_FONT_FAMILY, DEFAULT_EDITOR_FONT_SIZE, DEFAULT_TREE_FONT_FAMILY, DEFAULT_TREE_FONT_SIZE, DEFAULT_UI_FONT_FAMILY, DEFAULT_UI_FONT_SIZE, MINIMAP_WIDTH_MAX, MINIMAP_WIDTH_MIN, MINIMAP_WIDTH_STEP, MinimapMode, RightPaneMode, SIDEBAR_DEFAULT_WIDTH, SIDEBAR_MAX_WIDTH, SIDEBAR_MIN_WIDTH, SettingsSectionPreference, ThemeModePreference, ThemeSelection, TreeSortMode, UI_ZOOM_MAX, UI_ZOOM_MIN, VaultSession, next_read_aloud_style, read_aloud_style_label, save_settings, save_vault_session}, speech::{SpeechChunkPolicy, build_speech_plan_with_policy}, vault` |
| `inkvault_search_index::{IndexCommand, IndexDocument, IndexE…` | use | 137–141 | 5 | — | `inkvault_search_index::{IndexCommand, IndexDocument, IndexExpectedDocument, IndexWriter, QueryInterpretationKind, SearchRequest, SearchScope, SearchWorker, SearchWorkerResult, keyboard_layout_alternative, query` |
| `insert` | method | 1458–1474 | 17 | — | `impl EditorTableMetricsCache` |
| `insert_find_text` | method | 9681–9688 | 8 | — | `impl WorkspaceWindow` |
| `install_sidebar_scroll_handlers` | method | 15302–15350 | 49 | — | `impl WorkspaceWindow` |
| `invalidate_search_dispatch` | method | 7783–7793 | 11 | — | `impl WorkspaceWindow` |
| `is_temporary_workspace` | method | 7866–7875 | 10 | — | `impl WorkspaceWindow` |
| `iteration27_rename_tests` | mod | 25247–25248 | 2 | — | — |
| `iteration33_table_layout_tests` | mod | 25244–25245 | 2 | — | — |
| `jump_scrollbar_from_pointer` | method | 13429–13459 | 31 | — | `impl WorkspaceWindow` |
| `keep_mine` | method | 14804–14832 | 29 | — | `impl WorkspaceWindow` |
| `keystroke_attempts_edit` | method | 10306–10318 | 13 | — | `impl WorkspaceWindow` |
| `landing` | mod | 672–672 | 1 | — | — |
| `landing::LandingWindow` | use | 673–673 | 1 | pub | `landing` |
| `leave_spotlight_scope` | method | 8269–8278 | 10 | — | `impl WorkspaceWindow` |
| `len` | method | 1001–1006 | 6 | — | `impl EditorTextLayout` |
| `lifecycle_helpers` | mod | 25235–25235 | 1 | — | — |
| `lifecycle_helpers::*` | use | 25236–25236 | 1 | — | `lifecycle_helpers` |
| `line_height` | method | 1008–1013 | 6 | — | `impl EditorTextLayout` |
| `live_find_matches` | method | 9618–9631 | 14 | — | `impl WorkspaceWindow` |
| `live_position_for_historical_offset` | method | 11597–11624 | 28 | — | `impl WorkspaceWindow` |
| `managed_mirror_forced_base` | method | 15737–15753 | 17 | — | `impl WorkspaceWindow` |
| `mark_decorations_dirty` | method | 15059–15061 | 3 | — | `impl WorkspaceWindow` |
| `mark_session_dirty` | method | 14977–14985 | 9 | — | `impl WorkspaceWindow` |
| `markdown_formatting_document` | method | 13928–13951 | 24 | — | `impl WorkspaceWindow` |
| `marked_text_range` | method | 23752–23789 | 38 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `maybe_autosave` | method | 11641–11662 | 22 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_find` | method | 9730–9763 | 34 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_minimap` | method | 10372–10451 | 80 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_search` | method | 8485–8614 | 130 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_search_highlights` | method | 8756–8801 | 46 | — | `impl WorkspaceWindow` |
| `maybe_dispatch_spellcheck` | method | 8842–8902 | 61 | — | `impl WorkspaceWindow` |
| `maybe_persist_decorations` | method | 15063–15121 | 59 | — | `impl WorkspaceWindow` |
| `maybe_persist_session` | method | 14987–15046 | 60 | — | `impl WorkspaceWindow` |
| `maybe_reconcile_index_health` | method | 4377–4605 | 229 | — | `impl WorkspaceWindow` |
| `minimap_band_geometry` | method | 11440–11454 | 15 | — | `impl WorkspaceWindow` |
| `minimap_band_scale` | method | 11415–11423 | 9 | — | `impl WorkspaceWindow` |
| `minimap_bottom_padding_units` | method | 10578–10589 | 12 | — | `impl WorkspaceWindow` |
| `minimap_effective_max_columns` | method | 10453–10459 | 7 | — | `impl WorkspaceWindow` |
| `minimap_pointer_ratio` | method | 11462–11466 | 5 | — | `impl WorkspaceWindow` |
| `minimap_scroll_progress` | method | 10564–10576 | 13 | — | `impl WorkspaceWindow` |
| `minimap_should_reserve` | method | 10461–10482 | 22 | — | `impl WorkspaceWindow` |
| `minimap_total_rows` | method | 11456–11460 | 5 | — | `impl WorkspaceWindow` |
| `minimap_viewport_rows` | method | 10484–10562 | 79 | — | `impl WorkspaceWindow` |
| `move_filter_caret` | method | 7333–7335 | 3 | — | `impl WorkspaceWindow` |
| `move_filter_caret_to_edge` | method | 7337–7340 | 4 | — | `impl WorkspaceWindow` |
| `move_global_search_selection` | method | 7741–7760 | 20 | — | `impl WorkspaceWindow` |
| `move_search_input_caret` | method | 7475–7499 | 25 | — | `impl WorkspaceWindow` |
| `move_search_input_caret_to_edge` | method | 7501–7516 | 16 | — | `impl WorkspaceWindow` |
| `move_tab_by` | method | 14574–14592 | 19 | — | `impl WorkspaceWindow` |
| `move_vertical_caret_visual` | method | 5912–5985 | 74 | — | `impl WorkspaceWindow` |
| `navigate_find_match` | method | 9868–9918 | 51 | — | `impl WorkspaceWindow` |
| `navigate_history` | method | 4748–4786 | 39 | — | `impl WorkspaceWindow` |
| `navigate_to_file` | method | 4644–4694 | 51 | — | `impl WorkspaceWindow` |
| `new` | method | 1711–1728 | 18 | — | `impl EditorSurface` |
| `new` | method | 2350–2745 | 396 | pub | `impl WorkspaceWindow` |
| `new_folder_button` | method | 18303–18331 | 29 | — | `impl WorkspaceWindow` |
| `new_note_button` | method | 18273–18301 | 29 | — | `impl WorkspaceWindow` |
| `next_stamp` | method | 1478–1481 | 4 | — | `impl EditorPreparedBlockCache` |
| `next_stamp` | method | 1550–1553 | 4 | — | `impl EditorShapedLineCache` |
| `next_stamp` | method | 1619–1622 | 4 | — | `impl EditorNumberShapeCache` |
| `normalized_search_input_utf16_range` | method | 7005–7011 | 7 | — | `impl WorkspaceWindow` |
| `normalized_vault_switcher_utf16_range` | method | 6814–6820 | 7 | — | `impl WorkspaceWindow` |
| `on_close_tab` | method | 14668–14673 | 6 | — | `impl WorkspaceWindow` |
| `on_copy` | method | 14317–14334 | 18 | — | `impl WorkspaceWindow` |
| `on_cut` | method | 14335–14352 | 18 | — | `impl WorkspaceWindow` |
| `on_find_in_file` | method | 10107–10109 | 3 | — | `impl WorkspaceWindow` |
| `on_insert_separator` | method | 14104–14106 | 3 | — | `impl WorkspaceWindow` |
| `on_keep_mine` | method | 14834–14836 | 3 | — | `impl WorkspaceWindow` |
| `on_key_down` | method | 5245–5556 | 312 | — | `impl WorkspaceWindow` |
| `on_new_folder` | method | 14704–14708 | 5 | — | `impl WorkspaceWindow` |
| `on_new_note` | method | 14699–14703 | 5 | — | `impl WorkspaceWindow` |
| `on_next_tab` | method | 14675–14677 | 3 | — | `impl WorkspaceWindow` |
| `on_open_link` | method | 10092–10105 | 14 | — | `impl WorkspaceWindow` |
| `on_open_settings` | method | 10126–10128 | 3 | — | `impl WorkspaceWindow` |
| `on_open_vault` | method | 12207–12209 | 3 | — | `impl WorkspaceWindow` |
| `on_open_vault_manager` | method | 10130–10137 | 8 | — | `impl WorkspaceWindow` |
| `on_paste` | method | 14353–14370 | 18 | — | `impl WorkspaceWindow` |
| `on_paste_plain_text` | method | 14371–14391 | 21 | — | `impl WorkspaceWindow` |
| `on_previous_tab` | method | 14679–14681 | 3 | — | `impl WorkspaceWindow` |
| `on_quick_open` | method | 13744–13771 | 28 | — | `impl WorkspaceWindow` |
| `on_redo` | method | 13909–13916 | 8 | — | `impl WorkspaceWindow` |
| `on_reload_disk` | method | 14863–14865 | 3 | — | `impl WorkspaceWindow` |
| `on_rename_selected` | method | 6714–6723 | 10 | — | `impl WorkspaceWindow` |
| `on_save_copy` | method | 14901–14903 | 3 | — | `impl WorkspaceWindow` |
| `on_save_note` | method | 13847–13899 | 53 | — | `impl WorkspaceWindow` |
| `on_search_all` | method | 13797–13799 | 3 | — | `impl WorkspaceWindow` |
| `on_select_all` | method | 14392–14411 | 20 | — | `impl WorkspaceWindow` |
| `on_toggle_bold` | method | 14057–14059 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_code_block` | method | 14083–14090 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_editor_focus` | method | 12727–12734 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_find_replace` | method | 10111–10124 | 14 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_1` | method | 14092–14094 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_2` | method | 14096–14098 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_heading_3` | method | 14100–14102 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_inline_code` | method | 14074–14081 | 8 | — | `impl WorkspaceWindow` |
| `on_toggle_italic` | method | 14061–14063 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_sidebar` | method | 12736–12738 | 3 | — | `impl WorkspaceWindow` |
| `on_toggle_strikethrough` | method | 14065–14072 | 8 | — | `impl WorkspaceWindow` |
| `on_tree_click` | method | 4926–4956 | 31 | — | `impl WorkspaceWindow` |
| `on_tree_double_click` | method | 4973–4988 | 16 | — | `impl WorkspaceWindow` |
| `on_undo` | method | 13901–13908 | 8 | — | `impl WorkspaceWindow` |
| `on_zoom_in` | method | 10139–10143 | 5 | — | `impl WorkspaceWindow` |
| `on_zoom_out` | method | 10145–10149 | 5 | — | `impl WorkspaceWindow` |
| `on_zoom_reset` | method | 10151–10155 | 5 | — | `impl WorkspaceWindow` |
| `open_empty_tab` | method | 4701–4713 | 13 | — | `impl WorkspaceWindow` |
| `open_find_in_file` | method | 9211–9220 | 10 | — | `impl WorkspaceWindow` |
| `open_find_replace` | method | 9222–9233 | 12 | — | `impl WorkspaceWindow` |
| `open_known_vault` | method | 12769–12776 | 8 | — | `impl WorkspaceWindow` |
| `open_link_at` | method | 10036–10090 | 55 | — | `impl WorkspaceWindow` |
| `open_settings` | method | 12793–12818 | 26 | — | `impl WorkspaceWindow` |
| `open_vault_manager` | method | 12778–12791 | 14 | — | `impl WorkspaceWindow` |
| `ordered_activity_rail_plugin_commands` | method | 16899–16925 | 27 | — | `impl WorkspaceWindow` |
| `ordered_activity_rail_system_keys` | method | 16888–16897 | 10 | — | `impl WorkspaceWindow` |
| `overlays` | mod | 744–744 | 1 | — | — |
| `overlays::*` | use | 745–745 | 1 | — | `overlays` |
| `page_control` | method | 19756–19804 | 49 | — | `impl WorkspaceWindow` |
| `page_editor_viewport` | method | 10973–11039 | 67 | — | `impl WorkspaceWindow` |
| `paste_editor_clipboard` | method | 14247–14257 | 11 | — | `impl WorkspaceWindow` |
| `paste_editor_clipboard_inner` | method | 14264–14298 | 35 | — | `impl WorkspaceWindow` |
| `paste_editor_clipboard_literal` | method | 14259–14262 | 4 | — | `impl WorkspaceWindow` |
| `paste_filter_clipboard` | method | 7441–7449 | 9 | — | `impl WorkspaceWindow` |
| `paste_find_clipboard` | method | 9633–9647 | 15 | — | `impl WorkspaceWindow` |
| `paste_rename_clipboard` | method | 6193–6203 | 11 | — | `impl WorkspaceWindow` |
| `paste_search_input_clipboard` | method | 14231–14237 | 7 | — | `impl WorkspaceWindow` |
| `paste_vault_switcher_clipboard` | method | 14187–14195 | 9 | — | `impl WorkspaceWindow` |
| `persist_app_settings` | method | 12616–12626 | 11 | — | `impl WorkspaceWindow` |
| `persist_vault_metadata` | method | 12578–12586 | 9 | — | `impl WorkspaceWindow` |
| `persist_vault_presentation` | method | 12588–12614 | 27 | — | `impl WorkspaceWindow` |
| `place_manual_flat_file_path_after` | method | 12380–12414 | 35 | — | `impl WorkspaceWindow` |
| `place_manual_tree_path_after` | method | 12326–12378 | 53 | — | `impl WorkspaceWindow` |
| `platform_edit_applied` | method | 5605–5629 | 25 | — | `impl WorkspaceWindow` |
| `plugin_manifest_color` | fn | 845–859 | 15 | — | — |
| `plugins` | mod | 2343–2343 | 1 | — | — |
| `position_for_index` | method | 1024–1036 | 13 | — | `impl EditorTextLayout` |
| `preference` | method | 796–807 | 12 | — | `impl SettingsSection` |
| `prepare_editor_surface` | method | 20102–20270 | 169 | — | `impl WorkspaceWindow` |
| `prepare_search_result_rows` | method | 18557–18607 | 51 | — | `impl WorkspaceWindow` |
| `progress_message` | method | 965–972 | 8 | — | `impl FileOperationKind` |
| `projection_generation` | method | 1730–1740 | 11 | — | `impl EditorSurface` |
| `prune` | method | 1531–1546 | 16 | — | `impl EditorPreparedBlockCache` |
| `prune` | method | 1600–1615 | 16 | — | `impl EditorShapedLineCache` |
| `prune` | method | 1669–1684 | 16 | — | `impl EditorNumberShapeCache` |
| `prune_unreferenced_clean_documents` | method | 14935–14943 | 9 | — | `impl WorkspaceWindow` |
| `queue_active_caret_reveal_after_layout` | method | 5669–5689 | 21 | — | `impl WorkspaceWindow` |
| `queue_managed_mirror_flush` | method | 15755–15758 | 4 | — | `impl WorkspaceWindow` |
| `queue_save` | method | 11664–11713 | 50 | — | `impl WorkspaceWindow` |
| `rail_button` | method | 21330–21383 | 54 | — | `impl WorkspaceWindow` |
| `rail_flat_files_button` | method | 18081–18096 | 16 | — | `impl WorkspaceWindow` |
| `rail_open_vault_button` | method | 18058–18079 | 22 | — | `impl WorkspaceWindow` |
| `rail_plugin_button` | method | 18098–18149 | 52 | — | `impl WorkspaceWindow` |
| `rail_plugin_overflow_button` | method | 18151–18197 | 47 | — | `impl WorkspaceWindow` |
| `rail_search_button` | method | 18037–18056 | 20 | — | `impl WorkspaceWindow` |
| `range_row_rects` | method | 1132–1214 | 83 | — | `impl EditorTextLayout` |
| `read_aloud` | mod | 2347–2347 | 1 | — | — |
| `read_aloud_helpers` | mod | 25194–25194 | 1 | — | — |
| `read_aloud_helpers::*` | use | 25195–25195 | 1 | — | `read_aloud_helpers` |
| `rebase_spellcheck_cache_after_edit` | method | 5587–5603 | 17 | — | `impl WorkspaceWindow` |
| `reconcile_manual_created_paths` | method | 12416–12442 | 27 | — | `impl WorkspaceWindow` |
| `record_editor_page_target` | method | 11313–11358 | 46 | — | `impl WorkspaceWindow` |
| `refresh_external_quick_open_items` | method | 7996–8031 | 36 | — | `impl WorkspaceWindow` |
| `refresh_global_search_fast` | method | 8185–8227 | 43 | — | `impl WorkspaceWindow` |
| `refresh_spotlight_fast` | method | 8033–8183 | 151 | — | `impl WorkspaceWindow` |
| `reindex_vault_deltas` | method | 4125–4336 | 212 | — | `impl WorkspaceWindow` |
| `release_filter_fields` | method | 7251–7260 | 10 | — | `impl WorkspaceWindow` |
| `reload_disk` | method | 14838–14861 | 24 | — | `impl WorkspaceWindow` |
| `reload_document_preserving_view` | method | 3944–3992 | 49 | — | `impl WorkspaceWindow` |
| `remove_external_entry_now` | method | 15673–15712 | 40 | — | `impl WorkspaceWindow` |
| `remove_vault_metadata_path_prefix` | method | 12295–12324 | 30 | — | `impl WorkspaceWindow` |
| `rename_helpers` | mod | 25178–25178 | 1 | — | — |
| `rename_helpers::*` | use | 25179–25179 | 1 | — | `rename_helpers` |
| `render` | method | 24162–24925 | 764 | — | `impl Render for EditorSurface` |
| `render` | method | 24929–25166 | 238 | — | `impl Render for WorkspaceWindow` |
| `render_activity_rail` | method | 21284–21328 | 45 | — | `impl WorkspaceWindow` |
| `render_activity_rail_plugin_overflow` | method | 18199–18271 | 73 | — | `impl WorkspaceWindow` |
| `render_conflict_banner` | method | 21075–21132 | 58 | — | `impl WorkspaceWindow` |
| `render_document_breadcrumbs` | method | 19133–19291 | 159 | — | `impl WorkspaceWindow` |
| `render_document_more_control` | method | 19632–19660 | 29 | — | `impl WorkspaceWindow` |
| `render_editor` | method | 20272–20354 | 83 | — | `impl WorkspaceWindow` |
| `render_editor_focus_control` | method | 19806–19829 | 24 | — | `impl WorkspaceWindow` |
| `render_editor_page_controls` | method | 19735–19754 | 20 | — | `impl WorkspaceWindow` |
| `render_filter_field` | method | 17031–17218 | 188 | — | `impl WorkspaceWindow` |
| `render_find_field` | method | 20473–20600 | 128 | — | `impl WorkspaceWindow` |
| `render_find_in_file` | method | 20602–21073 | 472 | — | `impl WorkspaceWindow` |
| `render_flat_files` | method | 16392–16886 | 495 | — | `impl WorkspaceWindow` |
| `render_font_picker` | method | 22423–22563 | 141 | — | `impl WorkspaceWindow` |
| `render_global_search` | method | 18695–19131 | 437 | — | `impl WorkspaceWindow` |
| `render_outline_pane` | method | 17593–17709 | 117 | — | `impl WorkspaceWindow` |
| `render_right_pane` | method | 17387–17479 | 93 | — | `impl WorkspaceWindow` |
| `render_right_pane_body` | method | 17504–17518 | 15 | — | `impl WorkspaceWindow` |
| `render_right_pane_header` | method | 17481–17502 | 22 | — | `impl WorkspaceWindow` |
| `render_right_pane_switcher` | method | 17795–17815 | 21 | — | `impl WorkspaceWindow` |
| `render_scrollbar` | method | 13671–13743 | 73 | — | `impl WorkspaceWindow` |
| `render_search_correction_strip` | method | 18432–18517 | 86 | — | `impl WorkspaceWindow` |
| `render_search_stats_strip` | method | 18519–18555 | 37 | — | `impl WorkspaceWindow` |
| `render_settings_content` | method | 22655–23386 | 732 | — | `impl WorkspaceWindow` |
| `render_settings_overlay` | method | 23388–23529 | 142 | — | `impl WorkspaceWindow` |
| `render_sidebar` | method | 17220–17385 | 166 | — | `impl WorkspaceWindow` |
| `render_sidebar_filter` | method | 17015–17029 | 15 | — | `impl WorkspaceWindow` |
| `render_spell_suggestion_menu` | method | 23531–23598 | 68 | — | `impl WorkspaceWindow` |
| `render_spotlight` | method | 21567–22049 | 483 | — | `impl WorkspaceWindow` |
| `render_spotlight_content_row` | method | 21460–21555 | 96 | — | `impl WorkspaceWindow` |
| `render_spotlight_row` | method | 21385–21458 | 74 | — | `impl WorkspaceWindow` |
| `render_spotlight_section_header` | method | 21557–21565 | 9 | — | `impl WorkspaceWindow` |
| `render_status` | method | 21150–21282 | 133 | — | `impl WorkspaceWindow` |
| `render_tabbar` | method | 19406–19630 | 225 | — | `impl WorkspaceWindow` |
| `render_topbar` | method | 19293–19404 | 112 | — | `impl WorkspaceWindow` |
| `render_tree` | method | 15868–16390 | 523 | — | `impl WorkspaceWindow` |
| `render_vault_switcher` | method | 22135–22321 | 187 | — | `impl WorkspaceWindow` |
| `render_vault_switcher_search_field` | method | 22051–22133 | 83 | — | `impl WorkspaceWindow` |
| `reobserve_external_existence_if_stale` | method | 7915–7948 | 34 | — | `impl WorkspaceWindow` |
| `reorder_activity_rail_item` | method | 16987–17013 | 27 | — | `impl WorkspaceWindow` |
| `replace_active_find_match` | method | 9327–9357 | 31 | — | `impl WorkspaceWindow` |
| `replace_active_find_match_and_navigate` | method | 9359–9416 | 58 | — | `impl WorkspaceWindow` |
| `replace_all_find_matches` | method | 9425–9447 | 23 | — | `impl WorkspaceWindow` |
| `replace_and_mark_text_in_range` | method | 23889–23983 | 95 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `replace_filter_text` | method | 7342–7354 | 13 | — | `impl WorkspaceWindow` |
| `replace_find_text` | method | 9690–9713 | 24 | — | `impl WorkspaceWindow` |
| `replace_search_input_text` | method | 7548–7599 | 52 | — | `impl WorkspaceWindow` |
| `replace_spelling` | method | 9124–9163 | 40 | — | `impl WorkspaceWindow` |
| `replace_text_in_range` | method | 23816–23887 | 72 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `replace_vault_switcher_text` | method | 6845–6892 | 48 | — | `impl WorkspaceWindow` |
| `request_animated_editor_scroll` | method | 10794–10805 | 12 | — | `impl WorkspaceWindow` |
| `request_animated_editor_scroll_centred` | method | 10836–10844 | 9 | — | `impl WorkspaceWindow` |
| `request_animated_editor_scroll_to_offset` | method | 10807–10834 | 28 | — | `impl WorkspaceWindow` |
| `request_close_other_tabs` | method | 14463–14480 | 18 | — | `impl WorkspaceWindow` |
| `request_close_tab` | method | 14594–14643 | 50 | — | `impl WorkspaceWindow` |
| `request_close_tabs` | method | 14494–14532 | 39 | — | `impl WorkspaceWindow` |
| `request_close_tabs_to_the_right` | method | 14482–14492 | 11 | — | `impl WorkspaceWindow` |
| `request_editor_scroll_tween` | method | 10846–10863 | 18 | — | `impl WorkspaceWindow` |
| `request_external_observation` | method | 3901–3917 | 17 | — | `impl WorkspaceWindow` |
| `request_flat_previews` | method | 15430–15519 | 90 | — | `impl WorkspaceWindow` |
| `request_outline_center` | method | 12903–12910 | 8 | — | `impl WorkspaceWindow` |
| `request_remove_external_entry` | method | 15714–15735 | 22 | — | `impl WorkspaceWindow` |
| `request_sidebar_reveal_for_active_file` | method | 15234–15254 | 21 | — | `impl WorkspaceWindow` |
| `request_spell_suggestions` | method | 9005–9037 | 33 | — | `impl WorkspaceWindow` |
| `request_vault_switch` | method | 11995–12086 | 92 | — | `impl WorkspaceWindow` |
| `reset_caret_blink` | method | 3068–3071 | 4 | — | `impl WorkspaceWindow` |
| `reset_minimap_for_navigation` | method | 10338–10346 | 9 | — | `impl WorkspaceWindow` |
| `resolve_find_reveal_anchor` | method | 9829–9851 | 23 | — | `impl WorkspaceWindow` |
| `restore_active_view_state` | method | 4876–4924 | 49 | — | `impl WorkspaceWindow` |
| `restore_pending_flat_scroll` | method | 15535–15547 | 13 | — | `impl WorkspaceWindow` |
| `restore_pending_tree_scroll` | method | 15521–15533 | 13 | — | `impl WorkspaceWindow` |
| `revalidate_active_document_on_activation` | method | 3919–3942 | 24 | — | `impl WorkspaceWindow` |
| `revalidate_loaded_documents_from_hints` | method | 3994–4028 | 35 | — | `impl WorkspaceWindow` |
| `reveal_active_caret` | method | 5809–5910 | 102 | — | `impl WorkspaceWindow` |
| `reveal_editor_source_offset` | method | 9986–10011 | 26 | — | `impl WorkspaceWindow` |
| `reveal_find_match` | method | 9920–9937 | 18 | — | `impl WorkspaceWindow` |
| `reveal_in_file_manager` | method | 6697–6712 | 16 | — | `impl WorkspaceWindow` |
| `reveal_pending_flat_file` | method | 15397–15413 | 17 | — | `impl WorkspaceWindow` |
| `reveal_pending_tree_file` | method | 15375–15395 | 21 | — | `impl WorkspaceWindow` |
| `reveal_search_results_page_when_visible` | method | 18609–18636 | 28 | — | `impl WorkspaceWindow` |
| `reveal_selected_search_result` | method | 18655–18672 | 18 | — | `impl WorkspaceWindow` |
| `reveal_spoken_document` | method | 3218–3249 | 32 | — | `impl WorkspaceWindow` |
| `rewrite_vault_metadata_path_prefix` | method | 12255–12293 | 39 | — | `impl WorkspaceWindow` |
| `right_pane_content` | method | 17520–17524 | 5 | — | `impl WorkspaceWindow` |
| `right_pane_mode_button` | method | 17817–17845 | 29 | — | `impl WorkspaceWindow` |
| `right_pane_outline` | method | 17526–17572 | 47 | — | `impl WorkspaceWindow` |
| `right_pane_resize_owns_cursor` | method | 12938–12942 | 5 | — | `impl WorkspaceWindow` |
| `right_pane_visible` | method | 12868–12877 | 10 | — | `impl WorkspaceWindow` |
| `save_copy` | method | 14867–14899 | 33 | — | `impl WorkspaceWindow` |
| `schedule_decorations_write` | method | 15048–15057 | 10 | — | `impl WorkspaceWindow` |
| `schedule_session_write` | method | 14968–14975 | 8 | — | `impl WorkspaceWindow` |
| `scroll_editor_from_minimap_wheel` | method | 10945–10971 | 27 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_bottom` | method | 20071–20100 | 30 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_list_offset` | method | 10611–10632 | 22 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_source_line` | method | 10591–10609 | 19 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_source_line_centred` | method | 10634–10662 | 29 | — | `impl WorkspaceWindow` |
| `scroll_editor_to_top` | method | 19979–20047 | 69 | — | `impl WorkspaceWindow` |
| `scroll_to_active_find_match` | method | 9945–9984 | 40 | — | `impl WorkspaceWindow` |
| `scrollbar_metrics` | method | 13258–13403 | 146 | — | `impl WorkspaceWindow` |
| `scrollbar_track_progress` | method | 11425–11438 | 14 | — | `impl WorkspaceWindow` |
| `search_accepts_platform_input` | method | 6990–6992 | 3 | — | `impl WorkspaceWindow` |
| `search_as_typed` | method | 7795–7808 | 14 | — | `impl WorkspaceWindow` |
| `search_captures_keyboard` | method | 6994–7003 | 10 | — | `impl WorkspaceWindow` |
| `search_helpers` | mod | 615–615 | 1 | — | — |
| `search_helpers::*` | use | 616–616 | 1 | — | `search_helpers` |
| `search_input_adjacent_caret_utf16` | method | 7456–7473 | 18 | — | `impl WorkspaceWindow` |
| `search_input_caret_utf16` | method | 7013–7025 | 13 | — | `impl WorkspaceWindow` |
| `search_input_selected_text` | method | 14205–14213 | 9 | — | `impl WorkspaceWindow` |
| `search_input_utf16_for_point` | method | 7036–7059 | 24 | — | `impl WorkspaceWindow` |
| `search_input_word_utf16` | method | 7104–7111 | 8 | — | `impl WorkspaceWindow` |
| `search_options_changed` | method | 7826–7842 | 17 | — | `impl WorkspaceWindow` |
| `search_query_mutated` | method | 7518–7534 | 17 | — | `impl WorkspaceWindow` |
| `select_all_editor` | method | 14300–14315 | 16 | — | `impl WorkspaceWindow` |
| `select_all_filter` | method | 7451–7454 | 4 | — | `impl WorkspaceWindow` |
| `select_all_find` | method | 9672–9679 | 8 | — | `impl WorkspaceWindow` |
| `select_all_rename` | method | 6205–6212 | 8 | — | `impl WorkspaceWindow` |
| `select_all_search_input` | method | 14239–14245 | 7 | — | `impl WorkspaceWindow` |
| `select_all_vault_switcher` | method | 14197–14203 | 7 | — | `impl WorkspaceWindow` |
| `selected_text_range` | method | 23685–23750 | 66 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `set_editor_font_size` | method | 10199–10214 | 16 | — | `impl WorkspaceWindow` |
| `set_find_options` | method | 9715–9728 | 14 | — | `impl WorkspaceWindow` |
| `set_font_family` | method | 22352–22367 | 16 | — | `impl WorkspaceWindow` |
| `set_right_pane_mode` | method | 12912–12926 | 15 | — | `impl WorkspaceWindow` |
| `set_right_pane_visible` | method | 12883–12901 | 19 | — | `impl WorkspaceWindow` |
| `set_search_input_selection` | method | 7027–7034 | 8 | — | `impl WorkspaceWindow` |
| `set_sidebar_sort` | method | 12689–12721 | 33 | — | `impl WorkspaceWindow` |
| `set_sidebar_visible` | method | 12628–12636 | 9 | — | `impl WorkspaceWindow` |
| `set_tab_color` | method | 14552–14572 | 21 | — | `impl WorkspaceWindow` |
| `set_tree_label` | method | 15123–15136 | 14 | — | `impl WorkspaceWindow` |
| `set_vault_switcher_selection` | method | 6836–6843 | 8 | — | `impl WorkspaceWindow` |
| `settings` | mod | 842–842 | 1 | — | — |
| `settings::SettingsWindow` | use | 843–843 | 1 | pub | `settings` |
| `settings_button` | method | 22565–22589 | 25 | — | `impl WorkspaceWindow` |
| `settings_font_button` | method | 22381–22421 | 41 | — | `impl WorkspaceWindow` |
| `settings_nav_item` | method | 22591–22619 | 29 | — | `impl WorkspaceWindow` |
| `settings_row` | method | 22621–22653 | 33 | — | `impl WorkspaceWindow` |
| `settle_editor_page_history` | method | 11372–11389 | 18 | — | `impl WorkspaceWindow` |
| `show_file_tree` | method | 12638–12653 | 16 | — | `impl WorkspaceWindow` |
| `show_find_event` | method | 3115–3129 | 15 | — | `impl WorkspaceWindow` |
| `show_flat_files` | method | 12655–12661 | 7 | — | `impl WorkspaceWindow` |
| `show_notice` | method | 3073–3078 | 6 | — | `impl WorkspaceWindow` |
| `show_read_only_edit_notice` | method | 10320–10336 | 17 | — | `impl WorkspaceWindow` |
| `sidebar_filter_folded` | method | 7181–7191 | 11 | — | `impl WorkspaceWindow` |
| `sidebar_follow_button` | method | 17888–17916 | 29 | — | `impl WorkspaceWindow` |
| `sidebar_resize_owns_cursor` | method | 12833–12843 | 11 | — | `impl WorkspaceWindow` |
| `sidebar_settings_button` | method | 18013–18035 | 23 | — | `impl WorkspaceWindow` |
| `source` | method | 956–963 | 8 | — | `impl FileOperationKind` |
| `spawn_create` | method | 14709–14713 | 5 | — | `impl WorkspaceWindow` |
| `spawn_create_with_parent` | method | 14725–14802 | 78 | — | `impl WorkspaceWindow` |
| `spawn_external_export` | method | 13842–13845 | 4 | — | `impl WorkspaceWindow` |
| `spawn_external_export_target` | method | 13800–13840 | 41 | — | `impl WorkspaceWindow` |
| `spawn_external_reconcile` | method | 15619–15633 | 15 | — | `impl WorkspaceWindow` |
| `spawn_file_operation` | method | 6504–6617 | 114 | — | `impl WorkspaceWindow` |
| `spawn_import_external_paths` | method | 3160–3208 | 49 | — | `impl WorkspaceWindow` |
| `spawn_open_note` | method | 4696–4699 | 4 | — | `impl WorkspaceWindow` |
| `spawn_workspace_switch` | method | 12116–12190 | 75 | — | `impl WorkspaceWindow` |
| `spell_suggestion_request_at` | method | 8963–9003 | 41 | — | `impl WorkspaceWindow` |
| `spoken_row_extent` | method | 1078–1130 | 53 | — | `impl EditorTextLayout` |
| `start_pending_editor_scroll_tween` | method | 10865–10943 | 79 | — | `impl WorkspaceWindow` |
| `starts_a_wrapped_row` | method | 1038–1059 | 22 | — | `impl EditorTextLayout` |
| `status_bar_inset` | method | 21134–21148 | 15 | — | `impl WorkspaceWindow` |
| `status_right_pane_toggle` | method | 17847–17886 | 40 | — | `impl WorkspaceWindow` |
| `status_sidebar_toggle` | method | 18394–18430 | 37 | — | `impl WorkspaceWindow` |
| `std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet…` | use | 142–151 | 10 | — | `std::{cell::{Cell, RefCell}, collections::{HashMap, HashSet, VecDeque}, ops::Range, path::PathBuf, rc::Rc, sync::Arc, thread, time` |
| `step_editor_font_size` | method | 10189–10197 | 9 | — | `impl WorkspaceWindow` |
| `stop_editor_drag_autoscroll` | method | 5220–5222 | 3 | — | `impl WorkspaceWindow` |
| `sync_editor_focus_mode_panels` | method | 19668–19693 | 26 | — | `impl WorkspaceWindow` |
| `sync_editor_list` | method | 19861–19977 | 117 | — | `impl WorkspaceWindow` |
| `sync_editor_top_anchor` | method | 10774–10779 | 6 | — | `impl WorkspaceWindow` |
| `sync_flat_list_rows` | method | 15173–15205 | 33 | — | `impl WorkspaceWindow` |
| `sync_media_session` | method | 3302–3359 | 58 | — | `impl WorkspaceWindow` |
| `sync_outline_list_rows` | method | 17711–17754 | 44 | — | `impl WorkspaceWindow` |
| `sync_reveal_to_active_cursor` | method | 5650–5667 | 18 | — | `impl WorkspaceWindow` |
| `sync_search_results_list` | method | 18638–18653 | 16 | — | `impl WorkspaceWindow` |
| `sync_session_model` | method | 14945–14966 | 22 | — | `impl WorkspaceWindow` |
| `sync_tree_list_rows` | method | 15138–15171 | 34 | — | `impl WorkspaceWindow` |
| `table_layout` | mod | 24155–24155 | 1 | — | — |
| `table_layout::*` | use | 24156–24156 | 1 | — | `table_layout` |
| `tests` | mod | 25241–25242 | 2 | — | — |
| `text` | method | 1315–1323 | 9 | — | `impl PendingEditorBlockLayout` |
| `text_for_range` | method | 23633–23683 | 51 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `text_measure` | mod | 669–669 | 1 | — | — |
| `text_measure::*` | use | 670–670 | 1 | — | `text_measure` |
| `text_utf16` | mod | 25175–25175 | 1 | pub(crate) | — |
| `text_utf16::*` | use | 25176–25176 | 1 | — | `text_utf16` |
| `tick` | method | 2747–3066 | 320 | — | `impl WorkspaceWindow` |
| `tick_editor_drag_autoscroll` | method | 5184–5218 | 35 | — | `impl WorkspaceWindow` |
| `title` | method | 783–794 | 12 | — | `impl SettingsSection` |
| `title` | method | 832–839 | 8 | — | `impl FontSettingTarget` |
| `toggle_editor_focus_mode` | method | 19695–19733 | 39 | — | `impl WorkspaceWindow` |
| `toggle_editor_width_mode` | method | 10278–10291 | 14 | — | `impl WorkspaceWindow` |
| `toggle_find_bar_width` | method | 9939–9943 | 5 | — | `impl WorkspaceWindow` |
| `toggle_find_replace_row` | method | 9235–9241 | 7 | — | `impl WorkspaceWindow` |
| `toggle_loose_search` | method | 7844–7849 | 6 | — | `impl WorkspaceWindow` |
| `toggle_read_only_mode` | method | 10255–10276 | 22 | — | `impl WorkspaceWindow` |
| `toggle_reading_mode` | method | 10216–10235 | 20 | — | `impl WorkspaceWindow` |
| `toggle_regex_search` | method | 7851–7854 | 4 | — | `impl WorkspaceWindow` |
| `toggle_right_pane` | method | 12879–12881 | 3 | — | `impl WorkspaceWindow` |
| `toggle_search_case` | method | 7856–7859 | 4 | — | `impl WorkspaceWindow` |
| `toggle_search_whole_word` | method | 7861–7864 | 4 | — | `impl WorkspaceWindow` |
| `toggle_show_markdown_source` | method | 10237–10253 | 17 | — | `impl WorkspaceWindow` |
| `toggle_sidebar` | method | 12723–12725 | 3 | — | `impl WorkspaceWindow` |
| `toggle_sidebar_follow_active` | method | 15352–15373 | 22 | — | `impl WorkspaceWindow` |
| `toggle_tab_lock` | method | 14534–14550 | 17 | — | `impl WorkspaceWindow` |
| `toggle_task_checkbox_at` | method | 4990–5021 | 32 | — | `impl WorkspaceWindow` |
| `toggle_tree_folder` | method | 4958–4971 | 14 | — | `impl WorkspaceWindow` |
| `toggle_vault_switcher` | method | 12740–12756 | 17 | — | `impl WorkspaceWindow` |
| `top_vault_selector` | method | 18333–18392 | 60 | — | `impl WorkspaceWindow` |
| `tree_sort_button` | method | 17918–17947 | 30 | — | `impl WorkspaceWindow` |
| `typography_generation` | method | 1742–1762 | 21 | — | `impl EditorSurface` |
| `ui_scale` | mod | 25191–25191 | 1 | — | — |
| `ui_scale::*` | use | 25192–25192 | 1 | — | `ui_scale` |
| `unmark_text` | method | 23791–23814 | 24 | — | `impl EntityInputHandler for WorkspaceWindow` |
| `update_activity_rail_drag` | method | 16941–16957 | 17 | — | `impl WorkspaceWindow` |
| `update_editor_drag_autoscroll` | method | 5143–5182 | 40 | — | `impl WorkspaceWindow` |
| `update_filter_drag` | method | 7305–7327 | 23 | — | `impl WorkspaceWindow` |
| `update_find_field_drag` | method | 20447–20471 | 25 | — | `impl WorkspaceWindow` |
| `update_minimap_drag` | method | 11524–11568 | 45 | — | `impl WorkspaceWindow` |
| `update_right_pane_resize` | method | 12944–12958 | 15 | — | `impl WorkspaceWindow` |
| `update_scrollbar_drag` | method | 13627–13656 | 30 | — | `impl WorkspaceWindow` |
| `update_search_input_drag` | method | 7113–7133 | 21 | — | `impl WorkspaceWindow` |
| `update_sidebar_resize` | method | 12845–12857 | 13 | — | `impl WorkspaceWindow` |
| `update_tree_drag` | method | 12458–12474 | 17 | — | `impl WorkspaceWindow` |
| `vault_display_name` | method | 3251–3260 | 10 | — | `impl WorkspaceWindow` |
| `vault_paths` | mod | 25238–25238 | 1 | — | — |
| `vault_paths::*` | use | 25239–25239 | 1 | — | `vault_paths` |
| `vault_switcher_accepts_platform_input` | method | 6810–6812 | 3 | — | `impl WorkspaceWindow` |
| `vault_switcher_caret_utf16` | method | 6822–6834 | 13 | — | `impl WorkspaceWindow` |
| `vault_switcher_selected_text` | method | 14156–14165 | 10 | — | `impl WorkspaceWindow` |
| `zoom_shortcut_targets_editor` | method | 10157–10187 | 31 | — | `impl WorkspaceWindow` |

</details>

<a id="f0-regen"></a>

### How to regenerate

```sh
# from the repository root
tools/rust-file-map/target/debug/rust-file-map crates/app/src/ui/window/mod.rs -o docs/working/inkvault-iteration-70-window-mod-rs-map.md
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

