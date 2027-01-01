# 1735 — A gene name is only what HGNC or NCI lists

Status: COMPLETE.
Landed: 9a9eb638c6b546961fc0564e0c9d603aacee4809

Milestone: 1.1
Reader: yes, because a name could open the wrong gene.

## Outcome

A gene name opens a gene only when HGNC, or after it the NCI Thesaurus, lists that name.

## Problem

`respelled` in `biomcp-query/src/gene/name_rule.rs` drops a leading "c" from a name that HGNC doesn't list. No source states that rule. `COS` opens MID1 and says `complete`. `cTNT`, cardiac troponin T, offers TNNT1 and C16orf82; the right gene is TNNT2. Dropping hyphens and spaces has the same weakness: a name can land on another gene without a source for it.

## Change

- The rule for the leading "c" goes.
- A name is compared with HGNC's symbols, earlier symbols and aliases without regard to hyphens and spaces, and counts only when exactly one gene has it. HGNC lists `c-MYC` and `c-kit`, so `cMYC` and `cKIT` go on working.
- What HGNC doesn't list is looked up among the synonyms of gene entries in the NCI Thesaurus, which gives cTNT = TNNT2, c-Met and c-erbB-2, joined to HGNC by the gene's number or symbol in that entry, never by likeness.
- `cFos` and `cABL` are listed by neither. They are not found, and the reply offers the search that finds them.
- The decision page `does-biomcp-guess-meaning-from-text.md` loses the row on unknown gene names.

## Proof

- COS, cTNT, cMYC, c-MYC, cKIT, cMET, cFos, cABL, MST-1, CT-BP, recorded, red where they change.
- The names of the gene cases: none that a source lists is lost. Each that changes is named here with old and new answer.

## Where this stands

Built. The rule that dropped a leading "c" is gone, and so is the exception that kept article and trial searches from comparing names without hyphens. All commands read a name in this order:

1. HGNC as typed.
2. UniProt's exact gene names, as before.
3. HGNC's symbols, earlier symbols and aliases without hyphens and spaces.
4. HGNC's approved names, compared the same way: insulin, Cadherin-19. Its alias names and earlier full names don't count, because some name diseases and drug classes: celiac disease is CTLA4 there, osteosarcoma RB1, statin EEF1A2. Of the approved names NCI gives none to a disease.
5. The NCI Thesaurus, in one request for all names. It opens a gene only when NCI gives the name to that gene alone, on its own record or its protein's, and the name is one letter, with or without a hyphen, in front of the gene's symbol (cMET, c-Mpl, hSMAD4) or of an alias that HGNC gives to that gene alone (cAKT). Any other gene of that name is offered, and the reply is `partial`. Names with spaces, such as Factor VIII, are asked too; a chromosome band isn't.

Step 5 differs from the text above, because NCI's synonyms don't show that a name means the gene: HDGC, a stomach cancer, is DSG2 there, and TIL, a lymphocyte, TLR1. Two looser builds were tried. One trusted NCI's proteins, the other opened a name that ends with the symbol; MLL-MAML2, a fusion, ends with MAML2.

The program also differs in this: HGNC lists c-fos and c-ABL as aliases, so cFos opens FOS and cABL opens ABL1.

Measured on HGNC's file of December 31, 2026 (hyphens, spaces and letter case aside), and on NCI's 13,115 gene and 11,784 protein records:

| Names | Count |
|---|---|
| HGNC's symbols and aliases that belong to several genes, all offered | 2,596 |
| HGNC's approved names | 45,624 |
| of these, shared by two genes, both offered | 9 |
| of these, another gene's symbol or alias | 0 |
| NCI's names that HGNC lacks | 91,978 |
| of these, opened by step 5 | 325 |
| of these, one gene offered | 73,206 |
| of these, several genes offered | 806 |
| of these, a gene that HGNC doesn't list | 171 |
| of these, no gene, such as families | 17,470 |

The program itself was asked for the 39,400 approved names without a comma, from HGNC's copy alone: each opened its gene or offered both. A comma separates names in `get gene`, so the other 6,224 can only be read by the script that counted.

The program was also asked for the 325 names of step 5, through NCI: each opened its gene. None is a symbol, alias or approved name of HGNC's, and no concept of NCI's outside genes and proteins has one, but for four lab tests that measure the protein. 17 begin with c, 250 with h. The other 58: ABRI ITM2B, AMan II MAN2A1, APKD2 PKD2, ATTR TTR, bFGF-R-1 FGFR1, BPAR JTB, DHAND2 HAND2, EAR-7 THRA, FNEPPK KRT16, GC1QBP C1QBP, GTFII-I GTF2I, I2PP2A SET, L-PGC-1alpha PPARGC1A, m-PTPe PTPRE, mAVO3 RICTOR, MMIF MIF, MrdgBbeta PITPNC1, MSCHAD HADH, mSIN1 MAPKAP1, MVCL VCL, N-ACHE ACHE, N-TAF1 TAF1, NIL16 IL16, nPKC-mu PRKD1, p53BP1 TP53BP1, P53BP2 TP53BP2, PCE-2 CES2, PNPI ADAMTS2, PSP-B SFTPB, pVHL VHL, RPTP-Sigma PTPRS, RPTPe PTPRE, s-SHIP INPP5D, s4-1BB TNFRSF9, sAXL AXL, sCD137 TNFRSF9, sCD14 CD14, sEGFR EGFR, sErbB-1 EGFR, sERBB2 ERBB2, sFLK-1 KDR, sIL-6R IL6R, sIL-6RA IL6R, sKDR KDR, SLOX1 OLR1, SNAPA NAPA, sOdf TNFSF11, sQC QPCT, SSAT-1 SAT1, sTNF-RI TNFRSF1A, sTNFRSF1A TNFRSF1A, sTNFRSF9 TNFRSF9, sVEGFR2 KDR, t-TRF1 TERF1, tBID BID, tGLI1 GLI1, TP53DINP1 TP53INP1, XRP2 RP2. ATTR, APKD2 and FNEPPK also stand for diseases outside NCI.

Changed answers of `get gene`, out of 312 names (every gene name of the cases, the 100 most used aliases, the names of this ticket) and 141 names that a reader chose to break the rule:

| Name | Before | Now |
|---|---|---|
| COS | MID1 | not found |
| CT-BP | TBP | not found |
| cTNT | offers TNNT1, C16orf82 | offers TNNT2 |
| cABL | offers ABL1, MTTP, DSP-AS1 | ABL1, by HGNC's c-ABL |
| MST-1 | MST1 | offers MST1, STK4 |
| CHD, CLA | HTT, SSB | offer CHDH, SELPLG |
| insulin, renin, leptin, cyclin-D1, Cadherin-19 | not found | INS, REN, LEP, CCND1, CDH19 |
| Carbonic-Anhydrase-IV | not found | offers CA6, NCI's gene; HGNC has the name as an alias name of CA4 |
| E-cadherin | not found | offers CDH1 |
| HER-1, BNP, Factor-VIII | not found | offer EGFR, NPPB, F8 |
| HPP | not found | offers PPY, SPTA1 |
| HDGC, TIL, MEK, PP2A, FLU | not found | offer DSG2, TLR1, MAP2K7, PTPA, ZMYND10 |
| cBRCA1, cBRCA2, cTP53, cBRAF, cNRAS (made up for a case) | the gene without the c | not found |

MST-1 is the only one of these names that main opened rightly and that is now only offered. Of the 200 or so other names with a leading "c" that NCI or HGNC states, two are too: c-sis and CXPD, because SIS and XPD are earlier symbols of PDGFB and ERCC2, not aliases. cMET, c-Mpl, cAKT and c-erbB-2 open the same genes as before, now by NCI. cMYC, cKIT, cFos, cJun and cSRC do so by HGNC's aliases. Article and trial searches for cMYC, which found no gene before, now search MYC.

An absent name in `get gene` offers `search gene` when that search finds something. For COS and CT-BP it finds nothing, so nothing is offered.

UniProt's step stays. NCI also lists HER1, but not CISK or CTBP.

Open:

- The larger index makes HGNC's first load slower: about 11 s instead of 9 in a debug build, and the stored copy 72 MB instead of 62. A copy stored before this change has no such index and is read whole for each name HGNC doesn't list as typed: 2.1 to 2.4 s instead of 0.1, until the copy is renewed.
