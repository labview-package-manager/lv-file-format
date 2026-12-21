# Heap tag and class reference

This page lists the node grammar details, class identifiers and field tags that
pylabview documents for version-b front-panel and block-diagram heaps
(`FPHb`, `BDHb`). It complements the [format atlas](index.md), which covers only
the grammar and the few tags this crate reads. Everything here is
reference-derived from pylabview `LVheap.py` and `LVblock.py` (see
[THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md)), was compiled on
2026-12-21, and has not been checked against saved files by this project.
Names are pylabview's, not NI's. Open questions are in the
[research register](research-register.md).

## Node header

Each node starts with two bytes. In big-endian bit order, the first byte holds
`size[7:5]`, the attribute-list flag in bit 4, `scope[3:2]` and the two high
bits of the raw tag in `[1:0]`; the second byte holds the low eight raw-tag
bits. If the raw tag is 1023, a signed 32-bit tag follows; otherwise the tag is
the raw tag minus 31. This agrees with the crate's reader.

| Field | Values |
|---|---|
| Scope | 0 open, 1 leaf (open and close in one node), 2 close; 3 is not defined |
| Size spec | 0 boolean false (no payload), 7 boolean true (no payload), 1 to 4 that many content bytes, 6 a variable-width length follows, 5 undefined (pylabview warns and reads no content) |

## Variable-width integers

| Name | Encoding |
|---|---|
| U124 | One byte; 255 means a `u16` follows, 254 means a `u32` follows |
| S124 | One signed byte; -128 means an `i16` follows, -127 means an `i32` follows |
| S24 | An `i16`; -0x8000 means an `i32` follows |

When the attribute flag is set, a U124 count is followed by that many pairs of
an S124 attribute ID and an S24 attribute value. When the size spec is 6 the
content length is a U124.

## System tags and attributes

| Namespace | ID | Name |
|---|---|---|
| Tag | -3 | `object` |
| Tag | -4 | `array` |
| Tag | -5 | `reference` |
| Tag | -6 | `arrayElement` |
| Tag | -7 | `rootObject` |
| Attribute | -2 | `class` (value is a class ID) |
| Attribute | -3 | `uid` |
| Attribute | -4 | `stockObj` |
| Attribute | -5 | `elements` |
| Attribute | -6 | `index` |
| Attribute | -7 | `stockSource` |

System tags are always active. Any other tag ID is resolved against the nearest
enclosing node that carries a `class` attribute. Attribute IDs not in the list
are kept as numbered properties. pylabview chooses a content decoder from the
tag, and in a few cases from the parent (array elements inherit the type of
their parent tag), as in the last table. The crate does not use these decoders.


## Object flags (field 172)

The `objFlags` field (tag 172, a standard integer) means different things by
owning object, and the same bit value can mean different things in different
contexts. An absent field is 0. These readings are from lvkit's survey of
extracted heaps and public NI documentation (lvkit corpus counts are its own);
treat each as a corpus-consistent decode, not a specification. The icon-style bit
is this project's own earlier finding (see the notices).

| Owner | Bits | Meaning | Confidence |
|---|---|---|---|
| Terminal DCO (`parm`, `nmxDCO`, `iUseDCO`) | 0 | Output when set, input when clear | Corpus-consistent; lets a reader find a signal's source when the terminal list does not start with it |
| Control `ddo`, part objects, free labels | 3 (0x8) | Hidden (Visible false at start) | Observed on controls shown later by a diagram |
| Control `ddo` | 9 (0x200); 9 and 7 (0x200, 0x80) | Disabled; disabled and greyed out | 0x80 never occurs without 0x200 in 13,262 VIs; disabled alone is mostly on indicators |
| Control `ddo` | 0 | Indicator when set | Corpus-consistent |
| `stdBool` `ddo` | (flags >> 16) and 7 | Mechanical action: bit 17 latch; bits 16 and 18 are the "until released" and "released" options, never together | Which of bits 16 and 18 is which is not proved |
| `cpdArith` node | (flags >> 16) and 7 | Operation: 0 add, 1 multiply, 2 and, 3 or, 4 xor; bit 19 is a separate flag | Corpus-verified over 923 nodes |
| Node `term` element | 23 (0x800000) | Terminal hidden (Visible Items off) | Counted over 2,500 diagrams |
| Search and Replace String (prim 3914) | 25 (0x2000000) | Regular expression mode on | One node in the corpus has it |
| Write to Text File (prim 8080) | 25 (0x2000000) | Convert EOL on (the default) | One node has it clear |
| Read from Text File (prim 8070) | 26 (0x4000000) | Another option bit, not decoded | Unexplained |
| In Range and Coerce (prim 1127) | 21 (0x200000), 20 (0x100000) | Include lower limit and include upper limit, in that order | Unverified; no source states which bit is which |
| Index Array index terminal DCO | 16 (0x10000) | Indexing disabled for that dimension | Corpus-consistent |
| `fPTerm` | 26 (0x4000000) | Icon style when set, data-type style when clear | This project's own finding, not corroborated by a reference |
| Cluster field `ddo` | 12 (0x1000) | Unknown; set on 13,035 fields lying inside their cluster, so not "hidden" | Unexplained |

A bit set on one owner says nothing about the same bit on another: 0x2000000 is
a node option on two primitives and unrelated elsewhere.

## Class identifiers

373 class identifiers from pylabview's `SL_CLASS_TAGS`. These are the values of the `class` attribute (attribute ID -2), a namespace separate from field tags.

| ID | Name | ID | Name | ID | Name | ID | Name |
|---|---|---|---|---|---|---|---|
| 0 | `fontRun` | 100 | `typeDef` | 226 | `digitalTable` | 320 | `forkNode` |
| 1 | `textHair` | 101 | `stdRamp` | 227 | `externalNode` | 321 | `joinNode` |
| 3 | `prNodeList` | 102 | `uCast` | 228 | `externalTun` | 322 | `scDiag` |
| 4 | `prFrameList` | 103 | `gRefDCO` | 229 | `polySelector` | 323 | `indArrInterface` |
| 5 | `prVIPartList` | 104 | `annex` | 230 | `listbox` | 324 | `leftFeedback` |
| 6 | `generic` | 105 | `stdListbox` | 231 | `treeControl` | 325 | `rightFeedback` |
| 7 | `list` | 106 | `extFunc` | 232 | `externalSignal` | 326 | `initFeedback` |
| 8 | `dataObj` | 107 | `extFuncArg` | 233 | `baseTableControl` | 327 | `qtCont` |
| 9 | `cosm` | 108 | `cpdArith` | 234 | `baseListbox` | 328 | `sharedVariable` |
| 10 | `label` | 109 | `cpdArithDCO` | 235 | `eventRegNode` | 329 | `sharedVariableDCO` |
| 11 | `multiCosm` | 124 | `crossList` | 236 | `eventRegItem` | 330 | `hiddenFBNode` |
| 12 | `bigMultiCosm` | 126 | `oHExt` | 237 | `constructorNode` | 331 | `overridableParm` |
| 13 | `multiLabel` | 127 | `conPane` | 238 | `plugInDDO` | 332 | `ternaryDDO` |
| 14 | `bigMultiLabel` | 128 | `loop` | 239 | `radioClust` | 333 | `decomposeRecomposeStructure` |
| 17 | `dCO` | 129 | `multiDiagSNode` | 240 | `externalStructNode` | 334 | `decomposeRecomposeTunnel` |
| 18 | `fPDCO` | 130 | `instrTypeRec` | 241 | `stubDDO` | 335 | `decomposeArrayNode` |
| 19 | `bDConstDCO` | 131 | `typeDesc` | 242 | `graphSplitBar` | 336 | `decomposeClusterNode` |
| 20 | `bDDCO` | 132 | `editSelectionBkUp` | 243 | `eventRItem` | 337 | `decomposeVariantNode` |
| 21 | `term` | 133 | `bHExt` | 244 | `eventRegCallback` | 338 | `decomposeMatchNode` |
| 22 | `fPTerm` | 134 | `transTable` | 245 | `eventRegCBItem` | 339 | `decomposeDataValRefNode` |
| 23 | `signal` | 135 | `textSelectionBkUp` | 246 | `externalDiagram` | 340 | `dataValRefPoserInterface` |
| 24 | `wire` | 136 | `objInfoTable` | 247 | `subVIFromCodeGenBkUp` | 341 | `decomposeDCO` |
| 25 | `hSignal` | 137 | `recipeBkUp` | 248 | `oldStatVIRef` | 342 | `decomposeClusterDCO` |
| 26 | `hNode` | 138 | `recipe` | 249 | `lTiming` | 343 | `poserInterface` |
| 27 | `diag` | 139 | `dataBkUp` | 250 | `timeDataNode` | 344 | `arrayPoserInterface` |
| 28 | `node` | 140 | `propNode` | 251 | `timeLoop` | 345 | `clusterPoserInterface` |
| 29 | `sRN` | 141 | `propItem` | 252 | `timeLoopExtNode` | 346 | `variantPoserInterface` |
| 30 | `sNode` | 142 | `hGrowCItem` | 253 | `simDiag` | 347 | `matchPoserInterface` |
| 31 | `growableNode` | 143 | `scale` | 254 | `simNode` | 349 | `mathScriptCallByRefNode` |
| 32 | `forLoop` | 144 | `scanfArg` | 255 | `compDiag` | 351 | `FBoxLine` |
| 33 | `whileLoop` | 145 | `printfArg` | 256 | `simTun` | 352 | `sceneGraphDisplayPart` |
| 34 | `lpTun` | 146 | `scanf` | 257 | `keyMapList` | 353 | `fxpUnbundle` |
| 35 | `innerLpTun` | 147 | `printf` | 258 | `xControl` | 354 | `fxpUnbundleDCO` |
| 36 | `lCnt` | 148 | `stdTag` | 259 | `statVIRef` | 355 | `decomposeArrayNodeDCO` |
| 37 | `lTst` | 149 | `selLabel` | 260 | `dynIUse` | 356 | `decomposeArraySplitNode` |
| 38 | `lMax` | 166 | `wizardData` | 261 | `xNode` | 357 | `arraySplitPoserInterface` |
| 39 | `lSR` | 168 | `hGrowNode` | 262 | `xTunnel` | 358 | `decomposeArraySPlitNodeDCO` |
| 40 | `rSR` | 169 | `invokeNode` | 263 | `xStructure` | 359 | `genIUse` |
| 41 | `sequence` | 170 | `invokeItem` | 264 | `xDiagram` | 361 | `parForWorkers` |
| 42 | `seqTun` | 171 | `oleVariant` | 265 | `xSignal` | 362 | `sharedVariableDynamicOpen` |
| 43 | `sLoc` | 172 | `grouper` | 266 | `dynPolyIUse` | 363 | `sharedVariableDynamicRead` |
| 44 | `select` | 173 | `iUseCore` | 267 | `dynLink` | 364 | `sharedVariableDynamicWrite` |
| 45 | `selTun` | 174 | `callByRefNode` | 268 | `udClassDDO` | 365 | `sharedVariableDynamicDCO` |
| 46 | `caseSel` | 175 | `stdCont` | 269 | `simDCO` | 366 | `conditionalFeedbackDCO` |
| 47 | `prim` | 176 | `cEData` | 270 | `baseRefNum` | 367 | `chunkSize` |
| 48 | `parm` | 177 | `subVIFromSelBkUp` | 271 | `privDataHelper` | 368 | `slaveFBInputNode` |
| 49 | `iUse` | 178 | `selListBkUp` | 272 | `propItemInfo` | 369 | `innerChunkSize` |
| 50 | `gRef` | 179 | `sNDCO` | 273 | `axItemInfo` | 370 | `mergeErrors` |
| 51 | `iUseDCO` | 180 | `scriptNode` | 274 | `dnetItemInfo` | 371 | `mergeErrorsDCO` |
| 52 | `mux` | 181 | `stdComboBox` | 275 | `udClassPropItemPrivInfo` | 372 | `dexChannelCreateNode` |
| 53 | `mxDCO` | 182 | `ctlRefConst` | 276 | `aInit` | 373 | `dexChannelShutdownNode` |
| 54 | `demux` | 183 | `ctlRefDCO` | 277 | `aInitDCO` | 374 | `lpTunConditionDCO` |
| 55 | `dmxDCO` | 184 | `stdMeasureData` | 278 | `aReshape` | 375 | `attachment` |
| 56 | `codeVI` | 185 | `aReplace` | 279 | `aReshapeDCO` | 500 | `ConpaneConnection` |
| 57 | `codeVIArg` | 186 | `aRepDCO` | 280 | `sharedGrowArrayNode` | 550 | `ComplexScalar` |
| 58 | `aBuild` | 187 | `aInsert` | 281 | `growArrayNode` | 551 | `Time128` |
| 59 | `aBuildDCO` | 188 | `aInsDCO` | 282 | `sharedGrowArrayDCO` | 600 | `Image` |
| 60 | `cABuild` | 189 | `aDelete` | 283 | `growArrayDCO` | 700 | `KeyMappingBinding` |
| 61 | `cABuildDCO` | 190 | `aDelDCO` | 284 | `pane` | 740 | `ExtFuncParam` |
| 62 | `concat` | 191 | `textNode` | 285 | `splitter` | 750 | `ExtFuncAdded` |
| 63 | `concatDCO` | 192 | `exprNode` | 286 | `dynIUseCore` | 800 | `SubCosm` |
| 64 | `decimate` | 193 | `cLStrObj` | 287 | `timeFlatSequenceFrame` | 900 | `EmbedObject` |
| 65 | `decimateDCO` | 194 | `stdLvVariant` | 288 | `xDataNode` | 901 | `SubLabel` |
| 66 | `interLeave` | 195 | `tabControl` | 289 | `sequenceFrame` | 902 | `SceneView` |
| 67 | `interLeaveDCO` | 196 | `placeholderNode` | 290 | `timeSequence` | 903 | `SceneColor` |
| 68 | `aIndx` | 197 | `polyIUse` | 291 | `timeFlatSequence` | 904 | `SceneEyePoint` |
| 69 | `aIDCO` | 198 | `polyIUseDCO` | 292 | `callParentDynIUse` | 905 | `TableAttribute` |
| 72 | `subset` | 199 | `page` | 293 | `matedLpTun` | 906 | `BrowseOptions` |
| 73 | `subsetDCO` | 200 | `tabArray` | 294 | `matedSeqTun` | 907 | `StorageRowCol` |
| 74 | `fBox` | 201 | `part` | 295 | `matedLSR` | 908 | `ColorPair` |
| 75 | `fBoxDCO` | 202 | `flatSequence` | 296 | `matedRSR` | 909 | `TreeNode` |
| 76 | `supC` | 203 | `flatSeqTun` | 297 | `scrollbar` | 910 | `RelativeRowCol` |
| 77 | `dDO` | 204 | `growViewObj` | 298 | `mathScriptNode` | 911 | `TabInfoItem` |
| 78 | `bDFixed` | 205 | `commentNode` | 299 | `mathScriptNodeDCO` | 912 | `PageInfoItem` |
| 79 | `stdBool` | 206 | `commentTun` | 300 | `sdfDiag` | 913 | `TreeElt` |
| 80 | `stdNum` | 207 | `stdSubPanel` | 301 | `sdfNode` | 914 | `ExpressionInfo` |
| 81 | `stdString` | 208 | `mergeSignal` | 302 | `sdfcompDiag` | 915 | `SelectorInfoElement` |
| 82 | `indArr` | 209 | `mergeSignalDCO` | 303 | `sdfTun` | 916 | `GrowTermInfo` |
| 83 | `stdClust` | 210 | `grid` | 304 | `sdfDCO` | 917 | `MappedPoint` |
| 84 | `stdVar` | 211 | `splitSignal` | 305 | `scenegraphdisplay` | 918 | `PlotData` |
| 85 | `stdRefNum` | 212 | `splitSignalDCO` | 306 | `htmlControl` | 919 | `CursorData` |
| 86 | `stdColorNum` | 213 | `eventStruct` | 307 | `codeWizard` | 920 | `PlotImages` |
| 87 | `stdRing` | 214 | `eventDataNode` | 308 | `cBoxDPIdx` | 921 | `CursorButtonsRec` |
| 88 | `stdSlide` | 215 | `eventDynDCO` | 309 | `cBoxDCODPIdx` | 922 | `PlotLegendData` |
| 89 | `stdKnob` | 216 | `eventTimeOut` | 310 | `abstractDiagram` | 923 | `DigitlaBusOrgClust` |
| 91 | `stdPath` | 217 | `dropFeedback` | 311 | `mathDiagram` | 924 | `ScaleLegendData` |
| 92 | `stdTable` | 218 | `masterWiz` | 312 | `basicObj` | 925 | `ScaleData` |
| 93 | `stdHandle` | 219 | `subWizard` | 313 | `regionNode` | 927 | `ObjNodeMapEntry` |
| 94 | `stdGraph` | 220 | `stateDiagWiz` | 314 | `stateNode` | 928 | `ObjMapEntry` |
| 95 | `stdPict` | 221 | `state` | 315 | `junctionNode` | 929 | `EventSpec` |
| 96 | `stdPixMap` | 222 | `transition` | 316 | `regionTun` | 930 | `SelectorRange` |
| 97 | `userItem` | 223 | `absTime` | 317 | `multiSegmentPipe` |  |  |
| 98 | `nmxDCO` | 224 | `numLabel` | 318 | `lDCO` |  |  |
| 99 | `nMux` | 225 | `tableControl` | 319 | `rDCO` |  |  |

## Field tags

616 generic field tags from pylabview's `OBJ_FIELD_TAGS`. A tag ID is interpreted through the nearest enclosing object that has a class attribute: that class may select a more specific tag list (below), and the generic list is the fallback. The same number can therefore name different fields under different classes.

| ID | Name | ID | Name | ID | Name | ID | Name |
|---|---|---|---|---|---|---|---|
| 1 | `activeDiag` | 155 | `nConnections` | 309 | `srcDCO4` | 473 | `scaleDIncr` |
| 2 | `activeMarker` | 156 | `nDims` | 310 | `cRectAbove` | 474 | `scaleDMinInc` |
| 3 | `activePlot` | 157 | `nInputs` | 311 | `cRectBelow` | 475 | `scaleDMultiplier` |
| 4 | `activeThumb` | 158 | `nLabels` | 312 | `variantIndex` | 476 | `scaleDOffset` |
| 5 | `activeXScale` | 159 | `nMajDivs` | 313 | `termListLength` | 477 | `scaleRRef` |
| 6 | `activeYScale` | 160 | `nRC` | 314 | `refListLength` | 478 | `scaleRngf` |
| 7 | `alarmName` | 161 | `nVisItems` | 315 | `hGrowNodeListLength` | 479 | `scaleCenter` |
| 8 | `bary` | 162 | `nmxFiller` | 316 | `dataTypeDesc` | 480 | `scaleRadius` |
| 9 | `bgColor` | 163 | `nodeInfo` | 317 | `hair` | 481 | `scaleRMin` |
| 10 | `bindings` | 164 | `nodeList` | 318 | `displayName` | 482 | `scaleRMax` |
| 11 | `blinkList` | 165 | `nodeName` | 319 | `selLabFlags` | 483 | `scaleFunIdx` |
| 12 | `borderColor` | 166 | `numFrozenCols` | 320 | `lastSelRow` | 484 | `scaleLoColor` |
| 13 | `botOrRight` | 167 | `numFrozenRows` | 321 | `lastSelCol` | 485 | `scaleHiColor` |
| 14 | `bounds` | 168 | `numRows` | 322 | `scrollPosV` | 486 | `scaleColorData` |
| 15 | `buf` | 169 | `numSubVIs` | 323 | `scrollPosH` | 487 | `minDataSel` |
| 16 | `callOffset` | 170 | `oMId` | 324 | `totalBounds` | 488 | `maxDataSel` |
| 17 | `callType` | 171 | `oRC` | 325 | `srcRect` | 489 | `pivotDataSel` |
| 18 | `callee` | 172 | `objFlags` | 326 | `labelPosRow` | 490 | `absTime_min` |
| 19 | `caller` | 173 | `omidDSOffset` | 327 | `labelPosCol` | 491 | `absTime_max` |
| 20 | `callerGlyphBounds` | 174 | `omidTDOffset` | 328 | `simparamOut` | 492 | `absTime_inc` |
| 21 | `caseSelDCO` | 175 | `omidTypeDesc` | 329 | `innerMate` | 493 | `baseListboxItemStrings` |
| 22 | `cboxDsOffset` | 176 | `orderList` | 330 | `outerMate` | 494 | `baseListboxDoubleClickedRow` |
| 23 | `cboxTdOffset` | 177 | `origin` | 331 | `flatSeq` | 495 | `baseListboxClickedColumnHeader` |
| 24 | `cbrIcon` | 178 | `otherSide` | 332 | `timeSeq` | 496 | `baseListboxDragRow` |
| 25 | `cinPath` | 179 | `outerR` | 333 | `slaveMods` | 497 | `listboxClickedCell` |
| 26 | `className` | 180 | `outputDCO` | 334 | `slaveOwner` | 498 | `listboxDisabledItems` |
| 27 | `clumpNum` | 181 | `outputNode` | 335 | `simConfigNode` | 499 | `listboxGlyphColumns` |
| 28 | `cnst` | 182 | `ownerSignal` | 336 | `simOutputNode` | 500 | `treeNodeArray` |
| 29 | `code` | 183 | `pBounds` | 337 | `glyphs` | 501 | `treeDragIntoRow` |
| 30 | `color` | 184 | `pMap` | 338 | `pUseStoredSize` | 502 | `arrayIndices` |
| 31 | `colorDSO` | 185 | `pMapOfst` | 339 | `pUseStoredPos` | 503 | `arraySelectionStart` |
| 32 | `colorTDO` | 186 | `pageList` | 340 | `pRuntimeType` | 504 | `arraySelectionEnd` |
| 33 | `cols` | 187 | `paneFlags` | 341 | `pRuntimeTop` | 505 | `comboBoxIndex` |
| 34 | `commentMode` | 188 | `paneHierarchy` | 342 | `pRuntimeLeft` | 506 | `comboBoxValues` |
| 35 | `companionDiag` | 189 | `paramIdx` | 343 | `pRuntimeWidth` | 507 | `tabArrayFirstTab` |
| 36 | `conId` | 190 | `paramTableOffset` | 344 | `pRuntimeHeight` | 508 | `tabArrayFg` |
| 37 | `conNum` | 191 | `parmIndex` | 345 | `pRuntimeMonitor` | 509 | `tabArrayBg` |
| 38 | `conPane` | 192 | `partID` | 346 | `libVersion` | 510 | `tabArrayTabInfoArray` |
| 39 | `confState` | 193 | `partOrder` | 347 | `ratio` | 511 | `tabControlPageSelValue` |
| 40 | `configNode` | 194 | `partsList` | 348 | `annexDDOFlag` | 512 | `tabControlPageInfoArray` |
| 41 | `connectorTM` | 195 | `pattern` | 349 | `xCtlState` | 513 | `StdNumMin` |
| 42 | `cons` | 196 | `pctTransparent` | 350 | `wizList` | 514 | `StdNumMax` |
| 43 | `contRect` | 197 | `permDCOList` | 351 | `lockedObjectList` | 515 | `StdNumInc` |
| 44 | `ctlDataObj` | 198 | `permutation` | 352 | `lockedSignalList` | 516 | `CBRExecAlias` |
| 45 | `dBounds` | 199 | `pixmap` | 353 | `masterStateEnum` | 517 | `CBRExecResolved` |
| 46 | `dIdx` | 200 | `pos` | 354 | `_Quit_StateEnum` | 518 | `CBRRefPathAlias` |
| 47 | `dataNodeList` | 201 | `preferredInstIndex` | 355 | `stopCodeEnum` | 519 | `CBRRefPath` |
| 48 | `dco` | 202 | `primIndex` | 356 | `stateLoop` | 520 | `CBRCfgMode` |
| 49 | `dcoAgg` | 203 | `primResID` | 357 | `stateCase` | 521 | `commentSelInfoArray` |
| 50 | `dcoFiller` | 204 | `priv` | 358 | `stateCaseOutputTunnel` | 522 | `commentSelLabData` |
| 51 | `dcoList` | 205 | `privDataList` | 359 | `stateList` | 523 | `GVNGrowTerms` |
| 52 | `ddo` | 206 | `propList` | 360 | `isSubVICall` | 524 | `GVNMaxGrowTerms` |
| 53 | `ddoIndex` | 207 | `refList` | 361 | `name` | 525 | `GVMinGVWidth` |
| 54 | `ddoList` | 208 | `resetJumpLabel` | 362 | `transitionEnum` | 526 | `GVHoodTermWidth` |
| 55 | `ddoListList` | 209 | `revisionInfoCreator` | 363 | `transitionCase` | 527 | `GVGrowTermsInfo` |
| 56 | `defaultDiag` | 210 | `revisionInfoTlkitID` | 364 | `transCaseOutputTunnel` | 528 | `PlugInDLLName` |
| 57 | `delDCO` | 211 | `revisionInfoTlkitVersion` | 365 | `transitionList` | 529 | `PlugInLoadProcName` |
| 58 | `depth` | 212 | `ringDsOffset` | 366 | `stateBounds` | 530 | `PropItemName` |
| 59 | `description` | 213 | `ringTdOffset` | 367 | `terminal` | 531 | `PropItemCode` |
| 60 | `diagDefined` | 214 | `root` | 368 | `stateConst` | 532 | `ActiveXItemDataSize` |
| 61 | `diagFiller1` | 215 | `rowHeight` | 369 | `exitAngle` | 533 | `ActiveXItemObjMgrFlags` |
| 62 | `diagFiller2` | 216 | `rsrDCO` | 370 | `entranceAngle` | 534 | `ActiveXItemOrigVarType` |
| 63 | `diagramList` | 217 | `rsrcID` | 371 | `stiffness` | 535 | `ActiveXItemOrigIndex` |
| 64 | `docBounds` | 218 | `rtPopupData` | 372 | `labelPos` | 536 | `DotNetItemDataSize` |
| 65 | `dsOffset` | 219 | `rtPopupString` | 373 | `pinCorner` | 537 | `DotNetItemObjMgrFlags` |
| 66 | `dsw` | 220 | `rtPopupVersion` | 374 | `currentlyScripting` | 538 | `DotNetItemDotNetFlags` |
| 67 | `dynBounds` | 221 | `rtdsoff` | 375 | `textNodeLabel` | 539 | `DotNetItemType` |
| 68 | `dynLink` | 222 | `savedState` | 376 | `heapFlags` | 540 | `SharedVariableCustomRule` |
| 69 | `eOracleIdx` | 223 | `screenRes` | 377 | `refreshFilter` | 541 | `GraphMPlot` |
| 70 | `ePtrOff` | 224 | `scriptName` | 378 | `plugInData` | 542 | `GraphActivePlot` |
| 71 | `eSizeOff` | 225 | `sdllName` | 379 | `xTunDDO` | 543 | `GraphActiveCursor` |
| 72 | `eltDCO` | 226 | `selLabData` | 380 | `gridFlags` | 544 | `GraphCursors` |
| 73 | `embedToken` | 227 | `selString` | 381 | `headerFiles` | 545 | `GraphFlags` |
| 74 | `errCode` | 228 | `selectionColor` | 382 | `sceneView` | 546 | `GraphTreeData` |
| 75 | `errIn` | 229 | `seqLocDCOList` | 383 | `lastAutoScale` | 547 | `GraphPlotImages` |
| 76 | `errOfst` | 230 | `sequenceList` | 384 | `autoScaleDelay` | 548 | `GraphAnnotations` |
| 77 | `errOut` | 231 | `shortCount` | 385 | `reserveCB` | 549 | `GraphActivePort` |
| 78 | `eventObj_unused` | 232 | `signalIndex` | 386 | `unreserveCB` | 550 | `GraphCursorButtons` |
| 79 | `fName` | 233 | `signalList` | 387 | `abortCB` | 551 | `GraphCursorLegendData` |
| 80 | `fgColor` | 234 | `simDiagFlags` | 388 | `paramInfo` | 552 | `GraphPlotLegendData` |
| 81 | `filler` | 235 | `simparam` | 389 | `extFuncFlags` | 553 | `GraphMinPlotNum` |
| 82 | `filterNodeList` | 236 | `simtype` | 390 | `tMI` | 554 | `GraphBusOrg` |
| 83 | `firstNodeIdx` | 237 | `simulationDiag` | 391 | `lineNumbers` | 555 | `GraphScalePalette` |
| 84 | `focusRow` | 238 | `sizeRect` | 392 | `fPath` | 556 | `GraphScaleData` |
| 85 | `format` | 239 | `slaveList_unused` | 393 | `mDate` | 557 | `IntensityGraphCT` |
| 86 | `formula` | 240 | `slocFiller` | 394 | `errHandle` | 558 | `IntensityGraphBMP` |
| 87 | `frontRow` | 241 | `snFiller` | 395 | `xTunnelDir` | 559 | `IntensityGraphBounds` |
| 88 | `funcTD` | 242 | `splitterFlags` | 396 | `sCFlag` | 560 | `SimDiagFeedThroughData` |
| 89 | `graphCursor` | 243 | `srDCOList` | 397 | `sCStNGuid` | 561 | `SimDiagSimNodeMapData` |
| 90 | `graphType` | 244 | `srcDCO` | 398 | `sCDiagSubType` | 562 | `SimDiagCompNodeMapData` |
| 91 | `growAreaBounds` | 245 | `stamp` | 399 | `sCDiagFlag` | 563 | `SimDiagSignalMapData` |
| 92 | `growObj` | 246 | `state` | 400 | `isLoopCaseTransition` | 564 | `SimDiagAdditionalData` |
| 93 | `growTermsList` | 247 | `stateTD` | 401 | `selectorXNode` | 565 | `SelectDefaultCase` |
| 94 | `growViewObj` | 248 | `streamData` | 402 | `iFeedbackLoop` | 566 | `SelectNRightType` |
| 95 | `hFlags` | 249 | `strings` | 403 | `cellPosRow` | 567 | `SelectRangeArray32` |
| 96 | `hGrowNodeList` | 250 | `structColor` | 404 | `cellPosCol` | 568 | `SelectRangeArray64` |
| 97 | `hSEnd` | 251 | `subPanelFlags` | 405 | `font` | 569 | `SelectStringArray` |
| 98 | `hSStart` | 252 | `subVIGlyphBounds` | 406 | `mode` | 570 | `EventNodeEvents` |
| 99 | `headerImage` | 253 | `symmetry` | 407 | `height` | 571 | `DefaultData` |
| 100 | `hierarchyColor` | 254 | `tInset` | 408 | `glyphIndex` | 572 | `ParForWorkers` |
| 101 | `histDSOffset` | 255 | `tabWidth` | 409 | `flags` | 573 | `ParForIndexDistribution` |
| 102 | `histTD` | 256 | `table` | 410 | `attributeList` | 574 | `StateData` |
| 103 | `histTDOffset` | 257 | `tableFlags` | 411 | `qtWidget` | 575 | `MinButSize` |
| 104 | `hoodBounds` | 258 | `tagDevice` | 412 | `fLoopCondTerm` | 576 | `possibleMSNDCOTypes` |
| 105 | `hotPoint` | 259 | `tagDisplayFilter` | 413 | `isInterface` | 577 | `feedbackNodeDelay` |
| 106 | `howGrow` | 260 | `tagSubTypeClass` | 414 | `loopLimitDCO` | 578 | `englishName` |
| 107 | `i` | 261 | `tagType` | 415 | `loopTestDCO` | 579 | `SharedVariableDynamicResID` |
| 108 | `iconBounds` | 262 | `tagTypeClass` | 416 | `overrideType` | 580 | `ParForNumStaticWorkers` |
| 109 | `id` | 263 | `tblOffset` | 417 | `maxWordLength` | 581 | `OMRCFlags` |
| 110 | `image` | 264 | `tdOffset` | 418 | `override` | 582 | `SimDiagSimParamData` |
| 111 | `inArrDCO` | 265 | `termBMPs` | 419 | `overflow` | 583 | `SelectSelLabFlags` |
| 112 | `inVILib` | 266 | `termBounds` | 420 | `quantize` | 584 | `SelectSelLabData` |
| 113 | `index` | 267 | `termHotPoint` | 421 | `tunOrdList` | 585 | `CommentSelLabFlags` |
| 114 | `indexPosCol` | 268 | `termList` | 422 | `multiSegPipeFlange1Size` | 586 | `CommentSelLabData` |
| 115 | `indexPosRow` | 269 | `textDivider` | 423 | `multiSegPipeFlange2Size` | 587 | `UDClassItemDataSize` |
| 116 | `indexing` | 270 | `textRec` | 424 | `multiSegPipeFlange1Depth` | 588 | `UDClassItemPropName` |
| 117 | `innerLpTunDCO` | 271 | `threadInfo` | 425 | `multiSegPipeFlange2Depth` | 589 | `ConstValue` |
| 118 | `innerR` | 272 | `timeDataNodeDMux` | 426 | `multiSegPipeWidth` | 590 | `EventNodeOccurrence` |
| 119 | `innerSeq` | 273 | `timeDataNodeMux` | 427 | `staticState` | 591 | `EventSelLabFlags` |
| 120 | `inplace` | 274 | `timeLoop` | 428 | `funcName` | 592 | `EventSelLabData` |
| 121 | `instance` | 275 | `timeOutDCO` | 429 | `mFilePath` | 593 | `ChunkSize` |
| 122 | `instanceSelector` | 276 | `tool` | 430 | `tagDLLPath` | 594 | `DebuggingEnabled` |
| 123 | `instrStyle` | 277 | `topOrLeft` | 430 | `recursiveFunc` | 595 | `SlaveFBInputNode` |
| 124 | `intermediateList` | 278 | `treeFlags` | 431 | `tagDLLName` | 596 | `HiddenFBNode` |
| 125 | `invokeFlags` | 279 | `tsH` | 432 | `poser` | 597 | `InnerChunkSize` |
| 126 | `keyMappingList` | 280 | `tunnelList` | 433 | `dataValRefDCO` | 598 | `savedSize` |
| 127 | `label` | 281 | `type` | 434 | `write` | 599 | `nodeFlags2` |
| 128 | `lastSignalKind` | 282 | `typeCode` | 435 | `showTimestamp` | 600 | `OutputInstanceNumberFromP` |
| 129 | `legendLbl` | 283 | `typeDesc` | 436 | `name4` | 601 | `CBRSaveStyle` |
| 130 | `lenDCO` | 284 | `userDiagram` | 437 | `privDataDSO` | 602 | `JoinCBRTimeout` |
| 131 | `lengthDCOList` | 285 | `vTblPtr` | 438 | `privDataTMI` | 603 | `OffScreenSceneView` |
| 132 | `level` | 286 | `varTypeDesc` | 439 | `disabledList` | 604 | `OffScreenGLContext` |
| 133 | `libPath` | 287 | `vblName` | 451 | `tunnelLink` | 605 | `scaleRMin32` |
| 134 | `listFlags` | 288 | `version` | 452 | `activeBus` | 606 | `scaleRMax32` |
| 135 | `listboxFlags` | 289 | `viPath` | 453 | `terminal_ID` | 607 | `TunnelType` |
| 136 | `loopEndDCO` | 290 | `viState` | 454 | `implementingNode` | 608 | `DefaultTunnelType` |
| 137 | `loopIndexDCO` | 291 | `visClust` | 455 | `fboxlineList` | 609 | `FpgaImplementation` |
| 138 | `loopTimingDCO` | 292 | `width` | 456 | `compressedWireTable` | 610 | `IsConditional` |
| 139 | `lpTunDCO` | 293 | `winFlags` | 457 | `sharedCloneAllocationFlags` | 611 | `ConditionDCOList` |
| 140 | `lsrDCOList` | 294 | `wireGlyphID` | 458 | `initOrderIndex` | 612 | `LpTunConditionDCO` |
| 141 | `mJasterWizard` | 295 | `wireID` | 459 | `ringSparseValues` | 613 | `MSNFlags` |
| 142 | `mask` | 296 | `wireTable` | 460 | `ringDisabledIndicies` | 614 | `arrayOfStringsIsCellArray` |
| 143 | `master_unused` | 297 | `wizData` | 461 | `scrollbarMin` | 615 | `MouseWheelSupport` |
| 144 | `masterPart` | 298 | `wizDataH` | 462 | `scrollbarMax` | 616 | `GraphMPlot2013` |
| 145 | `mate` | 299 | `wizDataID` | 463 | `scrollbarInc` | 617 | `GraphBusOrg2013` |
| 146 | `maxPaneSize` | 300 | `wizID` | 464 | `scrollbarVis` | 618 | `attachedObject` |
| 147 | `maxPanelSize` | 301 | `wizVersion` | 465 | `browseOptions` | 619 | `attachment` |
| 148 | `mclFlags` | 302 | `xflags` | 466 | `decomposeArraySplitNodeSplitDimension` | 620 | `ScaleAutoscalePadding` |
| 149 | `menuInstanceUsed` | 303 | `zPlaneList` | 467 | `rowHeaders` | 621 | `ThralledTunnelUID` |
| 150 | `methCode` | 304 | `zPlaneListList` | 468 | `columnHeaders` | 622 | `GraphCursors2014` |
| 151 | `methName` | 305 | `zoom` | 469 | `activeCell` | 623 | `GraphAnnotations2014` |
| 152 | `minPaneSize` | 306 | `srcDCO1` | 470 | `scaleDMin` | 624 | `kSLHDefaultValueMatchesCtlVI` |
| 153 | `minPanelSize` | 307 | `srcDCO2` | 471 | `scaleDMax` | 625 | `kSLHFieldDefaultValueMatchesCtlVI` |
| 154 | `nChunks` | 308 | `srcDCO3` | 472 | `scaleDStart` | 626 | `FpgaEnableBoundsMux` |

## Class-specific tag lists

Classes for which pylabview selects its own tag list before falling back to the generic one.

| Class | Tag list | Tags |
|---|---|---|
| `fontRun` | `OBJ_FONT_RUN_TAGS` | 11 |
| `textHair` | `OBJ_TEXT_HAIR_TAGS` | 11 |
| `Image` | `OBJ_IMAGE_TAGS` | 5 |
| `SubCosm` | `OBJ_SUBCOSM_TAGS` | 4 |
| `EmbedObject` | `OBJ_EMBED_OBJECT_TAGS` | 2 |
| `SceneView` | `OBJ_SCENE_GRAPH_TAGS` | 7 |
| `SceneColor` | `OBJ_SCENE_COLOR_TAGS` | 4 |
| `SceneEyePoint` | `OBJ_SCENE_EYE_POINT_TAGS` | 3 |
| `ComplexScalar` | `OBJ_COMPLEX_SCALAR_TAGS` | 2 |
| `TableAttribute` | `OBJ_ATTRIBUTE_LIST_ITEM_TAGS` | 10 |
| `Time128` | `OBJ_TIME128_TAGS` | 2 |
| `BrowseOptions` | `OBJ_BROWSE_OPTIONS_TAGS` | 6 |
| `StorageRowCol` | `OBJ_ROW_COL_TAGS` | 2 |
| `ColorPair` | `OBJ_COLOR_PAIR_TAGS` | 2 |
| `TreeNode` | `OBJ_TREE_NODE_TAGS` | 3 |
| `RelativeRowCol` | `OBJ_ROW_COL_TAGS` | 2 |
| `TabInfoItem` | `OBJ_TAB_INFO_ITEM_TAGS` | 5 |
| `PageInfoItem` | `OBJ_PAGE_INFO_ITEM_TAGS` | 4 |
| `MappedPoint` | `OBJ_MAPPED_POINT_TAGS` | 2 |
| `PlotData` | `OBJ_PLOT_DATA_TAGS` | 23 |
| `CursorData` | `OBJ_CURSOR_DATA_TAGS` | 25 |
| `PlotImages` | `OBJ_PLOT_IMAGES_TAGS` | 3 |
| `CursorButtonsRec` | `OBJ_CURS_BUTTONS_REC_TAGS` | 4 |
| `PlotLegendData` | `OBJ_PLOT_LEGEND_DATA_TAGS` | 3 |
| `DigitlaBusOrgClust` | `OBJ_DIGITAL_BUS_ORG_CLUST_TAGS` | 3 |
| `ScaleLegendData` | `OBJ_SCALE_LEGEND_DATA_TAGS` | 4 |
| `KeyMappingBinding` | `OBJ_KEY_MAPPING_TAGS` | 5 |
| `ScaleData` | `OBJ_SCALE_DATA_TAGS` | 10 |
| `ConpaneConnection` | `OBJ_CONNECTION_TAGS` | 4 |
| `GrowTermInfo` | `OBJ_GROW_TERM_INFO_TAGS` | 2 |
| `EventSpec` | `OBJ_EVENT_SPEC_TAGS` | 9 |
| `SelectorRange` | `OBJ_SELECTOR_RANGE_TAGS` | 5 |
| `multiDimArray` | `OBJ_MULTI_DIM_TAGS` | 2 |

## Tags whose content pylabview decodes by kind

Tag names that pylabview assigns a content decoder regardless of class. Other tags keep raw bytes. Names are field names without the `OF__` prefix; tags in a class-specific list are shown with that list.

| Content kind | Tags |
|---|---|
| Standard integer, length from node size | 136 tags, for example `activeMarker`, `partID`, `partOrder`, `objFlags`, `howGrow`, `masterPart`, `conId`, `dIdx` |
| Rectangle | `bounds`, `contRect`, `dBounds`, `pBounds`, `hoodBounds`, `iconBounds`, `growAreaBounds`, `docBounds`, `dynBounds`, `savedSize`, `termBounds`, `view` (OBJ_TEXT_HAIR_TAGS), `scaleRect` (OBJ_SCALE_DATA_TAGS), `Bounds` (OBJ_SUBCOSM_TAGS) |
| Point | `origin`, `minPaneSize`, `minPanelSize`, `termHotPoint`, `MinButSize`, `nRC`, `oRC`, `termOfst` (OBJ_GROW_TERM_INFO_TAGS) |
| String | `text` (OBJ_TEXT_HAIR_TAGS), `format`, `methName`, `nodeName`, `tagDLLName`, `DefaultData`, `PropItemName`, `plotName` (OBJ_PLOT_DATA_TAGS), `name` (OBJ_PLOT_LEGEND_DATA_TAGS), `name` (OBJ_SCALE_LEGEND_DATA_TAGS), `tag` (OBJ_TREE_NODE_TAGS) |
| Type identifier | `typeDesc`, `histTD`, `connectorTM`, `omidTypeDesc`, `dataTypeDesc` |
| Boolean | `FpgaEnableBoundsMux`, `left` (OBJ_CURS_BUTTONS_REC_TAGS), `right` (OBJ_CURS_BUTTONS_REC_TAGS), `up` (OBJ_CURS_BUTTONS_REC_TAGS), `down` (OBJ_CURS_BUTTONS_REC_TAGS), `menu` (OBJ_PLOT_LEGEND_DATA_TAGS), `autoScaleLock` (OBJ_SCALE_LEGEND_DATA_TAGS), `autoScale` (OBJ_SCALE_LEGEND_DATA_TAGS), `formatButton` (OBJ_SCALE_LEGEND_DATA_TAGS), `fxpIsSigned` (OBJ_PLOT_DATA_TAGS), `isBus` (OBJ_DIGITAL_BUS_ORG_CLUST_TAGS) |
| Type-described data fill | `StdNumMin`, `StdNumMax`, `StdNumInc` |
| Array of strings (elements are strings) | `strings`, `rowHeaders`, `columnHeaders` |
| Array of integers (elements are integers) | `arrayIndices`, `arraySelectionStart`, `arraySelectionEnd`, `arrayHandle` (OBJ_DIGITAL_BUS_ORG_CLUST_TAGS) |
| Complex-scalar leaf inside a data fill | `real` (OBJ_COMPLEX_SCALAR_TAGS), `imaginary` (OBJ_COMPLEX_SCALAR_TAGS) |
