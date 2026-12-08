      PROGRAM PIKLDR
C     Auto-generated bit-exact parity driver for PIKLVL (Rusty Etch).
      INTEGER CMN_BANDG(2048)
      COMMON /BANDG/ CMN_BANDG
      INTEGER A_LVLS1(2048)
      INTEGER A_LVLS2(2048)
      INTEGER A_CCSTOR(2048)
      INTEGER A_IDFLT
      INTEGER A_ISDIR
      INTEGER A_XC
      INTEGER A_NHIGH(2048)
      INTEGER A_NLOW(2048)
      INTEGER A_NACUM(2048)
      INTEGER A_SIZE(2048)
      INTEGER A_STPT(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_BANDG(IDX_K) = 1
  101 CONTINUE
      CMN_BANDG(1) = 2
      CMN_BANDG(2) = 3
      CMN_BANDG(3) = 4
      CMN_BANDG(4) = 1
      CMN_BANDG(5) = 2
      CMN_BANDG(6) = 3
      CMN_BANDG(7) = 4
      CMN_BANDG(8) = 1
      CMN_BANDG(9) = 2
      CMN_BANDG(10) = 3
      CMN_BANDG(11) = 4
      CMN_BANDG(12) = 1
      CMN_BANDG(13) = 2
      CMN_BANDG(14) = 3
      CMN_BANDG(15) = 4
      CMN_BANDG(16) = 1
      DO 102 IDX_K = 1, 2048
         A_LVLS1(IDX_K) = 1
  102 CONTINUE
      A_LVLS1(1) = 1
      A_LVLS1(2) = 2
      A_LVLS1(3) = 3
      A_LVLS1(4) = 4
      A_LVLS1(5) = 1
      A_LVLS1(6) = 2
      A_LVLS1(7) = 3
      A_LVLS1(8) = 4
      A_LVLS1(9) = 1
      A_LVLS1(10) = 2
      A_LVLS1(11) = 3
      A_LVLS1(12) = 4
      A_LVLS1(13) = 1
      A_LVLS1(14) = 2
      A_LVLS1(15) = 3
      A_LVLS1(16) = 4
      A_LVLS1(17) = 1
      A_LVLS1(18) = 2
      A_LVLS1(19) = 3
      A_LVLS1(20) = 4
      A_LVLS1(21) = 1
      A_LVLS1(22) = 2
      A_LVLS1(23) = 3
      A_LVLS1(24) = 4
      A_LVLS1(25) = 1
      A_LVLS1(26) = 2
      A_LVLS1(27) = 3
      A_LVLS1(28) = 4
      A_LVLS1(29) = 1
      A_LVLS1(30) = 2
      A_LVLS1(31) = 3
      A_LVLS1(32) = 4
      DO 103 IDX_K = 1, 2048
         A_LVLS2(IDX_K) = 1
  103 CONTINUE
      A_LVLS2(1) = 1
      A_LVLS2(2) = 2
      A_LVLS2(3) = 3
      A_LVLS2(4) = 4
      A_LVLS2(5) = 1
      A_LVLS2(6) = 2
      A_LVLS2(7) = 3
      A_LVLS2(8) = 4
      A_LVLS2(9) = 1
      A_LVLS2(10) = 2
      A_LVLS2(11) = 3
      A_LVLS2(12) = 4
      A_LVLS2(13) = 1
      A_LVLS2(14) = 2
      A_LVLS2(15) = 3
      A_LVLS2(16) = 4
      A_LVLS2(17) = 1
      A_LVLS2(18) = 2
      A_LVLS2(19) = 3
      A_LVLS2(20) = 4
      A_LVLS2(21) = 1
      A_LVLS2(22) = 2
      A_LVLS2(23) = 3
      A_LVLS2(24) = 4
      A_LVLS2(25) = 1
      A_LVLS2(26) = 2
      A_LVLS2(27) = 3
      A_LVLS2(28) = 4
      A_LVLS2(29) = 1
      A_LVLS2(30) = 2
      A_LVLS2(31) = 3
      A_LVLS2(32) = 4
      DO 104 IDX_K = 1, 2048
         A_CCSTOR(IDX_K) = 1
  104 CONTINUE
      A_CCSTOR(1) = 1
      A_CCSTOR(2) = 2
      A_CCSTOR(3) = 3
      A_CCSTOR(4) = 4
      A_CCSTOR(5) = 1
      A_CCSTOR(6) = 2
      A_CCSTOR(7) = 3
      A_CCSTOR(8) = 4
      A_CCSTOR(9) = 1
      A_CCSTOR(10) = 2
      A_CCSTOR(11) = 3
      A_CCSTOR(12) = 4
      A_CCSTOR(13) = 1
      A_CCSTOR(14) = 2
      A_CCSTOR(15) = 3
      A_CCSTOR(16) = 4
      A_CCSTOR(17) = 1
      A_CCSTOR(18) = 2
      A_CCSTOR(19) = 3
      A_CCSTOR(20) = 4
      A_CCSTOR(21) = 1
      A_CCSTOR(22) = 2
      A_CCSTOR(23) = 3
      A_CCSTOR(24) = 4
      A_CCSTOR(25) = 1
      A_CCSTOR(26) = 2
      A_CCSTOR(27) = 3
      A_CCSTOR(28) = 4
      A_CCSTOR(29) = 1
      A_CCSTOR(30) = 2
      A_CCSTOR(31) = 3
      A_CCSTOR(32) = 4
      A_IDFLT = 4
      A_ISDIR = 4
      A_XC = 4
      DO 105 IDX_K = 1, 2048
         A_NHIGH(IDX_K) = 1
  105 CONTINUE
      A_NHIGH(1) = 1
      A_NHIGH(2) = 2
      A_NHIGH(3) = 3
      A_NHIGH(4) = 4
      A_NHIGH(5) = 1
      A_NHIGH(6) = 2
      A_NHIGH(7) = 3
      A_NHIGH(8) = 4
      A_NHIGH(9) = 1
      A_NHIGH(10) = 2
      A_NHIGH(11) = 3
      A_NHIGH(12) = 4
      A_NHIGH(13) = 1
      A_NHIGH(14) = 2
      A_NHIGH(15) = 3
      A_NHIGH(16) = 4
      A_NHIGH(17) = 1
      A_NHIGH(18) = 2
      A_NHIGH(19) = 3
      A_NHIGH(20) = 4
      A_NHIGH(21) = 1
      A_NHIGH(22) = 2
      A_NHIGH(23) = 3
      A_NHIGH(24) = 4
      A_NHIGH(25) = 1
      A_NHIGH(26) = 2
      A_NHIGH(27) = 3
      A_NHIGH(28) = 4
      A_NHIGH(29) = 1
      A_NHIGH(30) = 2
      A_NHIGH(31) = 3
      A_NHIGH(32) = 4
      DO 106 IDX_K = 1, 2048
         A_NLOW(IDX_K) = 1
  106 CONTINUE
      A_NLOW(1) = 1
      A_NLOW(2) = 2
      A_NLOW(3) = 3
      A_NLOW(4) = 4
      A_NLOW(5) = 1
      A_NLOW(6) = 2
      A_NLOW(7) = 3
      A_NLOW(8) = 4
      A_NLOW(9) = 1
      A_NLOW(10) = 2
      A_NLOW(11) = 3
      A_NLOW(12) = 4
      A_NLOW(13) = 1
      A_NLOW(14) = 2
      A_NLOW(15) = 3
      A_NLOW(16) = 4
      A_NLOW(17) = 1
      A_NLOW(18) = 2
      A_NLOW(19) = 3
      A_NLOW(20) = 4
      A_NLOW(21) = 1
      A_NLOW(22) = 2
      A_NLOW(23) = 3
      A_NLOW(24) = 4
      A_NLOW(25) = 1
      A_NLOW(26) = 2
      A_NLOW(27) = 3
      A_NLOW(28) = 4
      A_NLOW(29) = 1
      A_NLOW(30) = 2
      A_NLOW(31) = 3
      A_NLOW(32) = 4
      DO 107 IDX_K = 1, 2048
         A_NACUM(IDX_K) = 1
  107 CONTINUE
      A_NACUM(1) = 1
      A_NACUM(2) = 2
      A_NACUM(3) = 3
      A_NACUM(4) = 4
      A_NACUM(5) = 1
      A_NACUM(6) = 2
      A_NACUM(7) = 3
      A_NACUM(8) = 4
      A_NACUM(9) = 1
      A_NACUM(10) = 2
      A_NACUM(11) = 3
      A_NACUM(12) = 4
      A_NACUM(13) = 1
      A_NACUM(14) = 2
      A_NACUM(15) = 3
      A_NACUM(16) = 4
      A_NACUM(17) = 1
      A_NACUM(18) = 2
      A_NACUM(19) = 3
      A_NACUM(20) = 4
      A_NACUM(21) = 1
      A_NACUM(22) = 2
      A_NACUM(23) = 3
      A_NACUM(24) = 4
      A_NACUM(25) = 1
      A_NACUM(26) = 2
      A_NACUM(27) = 3
      A_NACUM(28) = 4
      A_NACUM(29) = 1
      A_NACUM(30) = 2
      A_NACUM(31) = 3
      A_NACUM(32) = 4
      DO 108 IDX_K = 1, 2048
         A_SIZE(IDX_K) = 1
  108 CONTINUE
      A_SIZE(1) = 1
      A_SIZE(2) = 2
      A_SIZE(3) = 3
      A_SIZE(4) = 4
      A_SIZE(5) = 1
      A_SIZE(6) = 2
      A_SIZE(7) = 3
      A_SIZE(8) = 4
      A_SIZE(9) = 1
      A_SIZE(10) = 2
      A_SIZE(11) = 3
      A_SIZE(12) = 4
      A_SIZE(13) = 1
      A_SIZE(14) = 2
      A_SIZE(15) = 3
      A_SIZE(16) = 4
      A_SIZE(17) = 1
      A_SIZE(18) = 2
      A_SIZE(19) = 3
      A_SIZE(20) = 4
      A_SIZE(21) = 1
      A_SIZE(22) = 2
      A_SIZE(23) = 3
      A_SIZE(24) = 4
      A_SIZE(25) = 1
      A_SIZE(26) = 2
      A_SIZE(27) = 3
      A_SIZE(28) = 4
      A_SIZE(29) = 1
      A_SIZE(30) = 2
      A_SIZE(31) = 3
      A_SIZE(32) = 4
      DO 109 IDX_K = 1, 2048
         A_STPT(IDX_K) = 1
  109 CONTINUE
      A_STPT(1) = 1
      A_STPT(2) = 2
      A_STPT(3) = 3
      A_STPT(4) = 4
      A_STPT(5) = 1
      A_STPT(6) = 2
      A_STPT(7) = 3
      A_STPT(8) = 4
      A_STPT(9) = 1
      A_STPT(10) = 2
      A_STPT(11) = 3
      A_STPT(12) = 4
      A_STPT(13) = 1
      A_STPT(14) = 2
      A_STPT(15) = 3
      A_STPT(16) = 4
      A_STPT(17) = 1
      A_STPT(18) = 2
      A_STPT(19) = 3
      A_STPT(20) = 4
      A_STPT(21) = 1
      A_STPT(22) = 2
      A_STPT(23) = 3
      A_STPT(24) = 4
      A_STPT(25) = 1
      A_STPT(26) = 2
      A_STPT(27) = 3
      A_STPT(28) = 4
      A_STPT(29) = 1
      A_STPT(30) = 2
      A_STPT(31) = 3
      A_STPT(32) = 4
      CALL PIKLVL(A_LVLS1, A_LVLS2, A_CCSTOR, A_IDFLT, A_ISDIR, A_XC, A_NHIGH, A_NLOW, A_NACUM, A_SIZE, A_STPT, *110)
      RET_ALT = 0
      GO TO 111
  110 RET_ALT = 1
      GO TO 111
  111 CONTINUE
      WRITE (6, 900) 1
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      DO 112 IDX_K = 1, 2048
         IF (A_LVLS2(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'LVLS2', IDX_K, A_LVLS2(IDX_K)
         END IF
  112 CONTINUE
      WRITE (6, 908) 'ISDIR', 1, A_ISDIR
      DO 113 IDX_K = 1, 2048
         IF (A_NHIGH(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NHIGH', IDX_K, A_NHIGH(IDX_K)
         END IF
  113 CONTINUE
      DO 114 IDX_K = 1, 2048
         IF (A_NLOW(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NLOW', IDX_K, A_NLOW(IDX_K)
         END IF
  114 CONTINUE
      DO 115 IDX_K = 1, 2048
         IF (A_NACUM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NACUM', IDX_K, A_NACUM(IDX_K)
         END IF
  115 CONTINUE
      DO 116 IDX_K = 1, 2048
         IF (A_SIZE(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SIZE', IDX_K, A_SIZE(IDX_K)
         END IF
  116 CONTINUE
      DO 117 IDX_K = 1, 2048
         IF (A_STPT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STPT', IDX_K, A_STPT(IDX_K)
         END IF
  117 CONTINUE
      DO 118 IDX_K = 1, 2048
         IF (CMN_BANDG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDG', IDX_K, CMN_BANDG(IDX_K)
         END IF
  118 CONTINUE
C     ---- CASE 2 ----
      DO 119 IDX_K = 1, 2048
         CMN_BANDG(IDX_K) = 1
  119 CONTINUE
      CMN_BANDG(1) = 1
      CMN_BANDG(2) = 2
      CMN_BANDG(3) = 3
      CMN_BANDG(4) = 4
      CMN_BANDG(5) = 1
      CMN_BANDG(6) = 2
      CMN_BANDG(7) = 3
      CMN_BANDG(8) = 4
      CMN_BANDG(9) = 1
      CMN_BANDG(10) = 2
      CMN_BANDG(11) = 3
      CMN_BANDG(12) = 4
      CMN_BANDG(13) = 1
      CMN_BANDG(14) = 2
      CMN_BANDG(15) = 3
      CMN_BANDG(16) = 4
      DO 120 IDX_K = 1, 2048
         A_LVLS1(IDX_K) = 1
  120 CONTINUE
      A_LVLS1(1) = 4
      A_LVLS1(2) = 1
      A_LVLS1(3) = 2
      A_LVLS1(4) = 3
      A_LVLS1(5) = 4
      A_LVLS1(6) = 1
      A_LVLS1(7) = 2
      A_LVLS1(8) = 3
      A_LVLS1(9) = 4
      A_LVLS1(10) = 1
      A_LVLS1(11) = 2
      A_LVLS1(12) = 3
      A_LVLS1(13) = 4
      A_LVLS1(14) = 1
      A_LVLS1(15) = 2
      A_LVLS1(16) = 3
      A_LVLS1(17) = 4
      A_LVLS1(18) = 1
      A_LVLS1(19) = 2
      A_LVLS1(20) = 3
      A_LVLS1(21) = 4
      A_LVLS1(22) = 1
      A_LVLS1(23) = 2
      A_LVLS1(24) = 3
      A_LVLS1(25) = 4
      A_LVLS1(26) = 1
      A_LVLS1(27) = 2
      A_LVLS1(28) = 3
      A_LVLS1(29) = 4
      A_LVLS1(30) = 1
      A_LVLS1(31) = 2
      A_LVLS1(32) = 3
      DO 121 IDX_K = 1, 2048
         A_LVLS2(IDX_K) = 1
  121 CONTINUE
      A_LVLS2(1) = 4
      A_LVLS2(2) = 1
      A_LVLS2(3) = 2
      A_LVLS2(4) = 3
      A_LVLS2(5) = 4
      A_LVLS2(6) = 1
      A_LVLS2(7) = 2
      A_LVLS2(8) = 3
      A_LVLS2(9) = 4
      A_LVLS2(10) = 1
      A_LVLS2(11) = 2
      A_LVLS2(12) = 3
      A_LVLS2(13) = 4
      A_LVLS2(14) = 1
      A_LVLS2(15) = 2
      A_LVLS2(16) = 3
      A_LVLS2(17) = 4
      A_LVLS2(18) = 1
      A_LVLS2(19) = 2
      A_LVLS2(20) = 3
      A_LVLS2(21) = 4
      A_LVLS2(22) = 1
      A_LVLS2(23) = 2
      A_LVLS2(24) = 3
      A_LVLS2(25) = 4
      A_LVLS2(26) = 1
      A_LVLS2(27) = 2
      A_LVLS2(28) = 3
      A_LVLS2(29) = 4
      A_LVLS2(30) = 1
      A_LVLS2(31) = 2
      A_LVLS2(32) = 3
      DO 122 IDX_K = 1, 2048
         A_CCSTOR(IDX_K) = 1
  122 CONTINUE
      A_CCSTOR(1) = 4
      A_CCSTOR(2) = 1
      A_CCSTOR(3) = 2
      A_CCSTOR(4) = 3
      A_CCSTOR(5) = 4
      A_CCSTOR(6) = 1
      A_CCSTOR(7) = 2
      A_CCSTOR(8) = 3
      A_CCSTOR(9) = 4
      A_CCSTOR(10) = 1
      A_CCSTOR(11) = 2
      A_CCSTOR(12) = 3
      A_CCSTOR(13) = 4
      A_CCSTOR(14) = 1
      A_CCSTOR(15) = 2
      A_CCSTOR(16) = 3
      A_CCSTOR(17) = 4
      A_CCSTOR(18) = 1
      A_CCSTOR(19) = 2
      A_CCSTOR(20) = 3
      A_CCSTOR(21) = 4
      A_CCSTOR(22) = 1
      A_CCSTOR(23) = 2
      A_CCSTOR(24) = 3
      A_CCSTOR(25) = 4
      A_CCSTOR(26) = 1
      A_CCSTOR(27) = 2
      A_CCSTOR(28) = 3
      A_CCSTOR(29) = 4
      A_CCSTOR(30) = 1
      A_CCSTOR(31) = 2
      A_CCSTOR(32) = 3
      A_IDFLT = 1
      A_ISDIR = 1
      A_XC = 1
      DO 123 IDX_K = 1, 2048
         A_NHIGH(IDX_K) = 1
  123 CONTINUE
      A_NHIGH(1) = 4
      A_NHIGH(2) = 1
      A_NHIGH(3) = 2
      A_NHIGH(4) = 3
      A_NHIGH(5) = 4
      A_NHIGH(6) = 1
      A_NHIGH(7) = 2
      A_NHIGH(8) = 3
      A_NHIGH(9) = 4
      A_NHIGH(10) = 1
      A_NHIGH(11) = 2
      A_NHIGH(12) = 3
      A_NHIGH(13) = 4
      A_NHIGH(14) = 1
      A_NHIGH(15) = 2
      A_NHIGH(16) = 3
      A_NHIGH(17) = 4
      A_NHIGH(18) = 1
      A_NHIGH(19) = 2
      A_NHIGH(20) = 3
      A_NHIGH(21) = 4
      A_NHIGH(22) = 1
      A_NHIGH(23) = 2
      A_NHIGH(24) = 3
      A_NHIGH(25) = 4
      A_NHIGH(26) = 1
      A_NHIGH(27) = 2
      A_NHIGH(28) = 3
      A_NHIGH(29) = 4
      A_NHIGH(30) = 1
      A_NHIGH(31) = 2
      A_NHIGH(32) = 3
      DO 124 IDX_K = 1, 2048
         A_NLOW(IDX_K) = 1
  124 CONTINUE
      A_NLOW(1) = 4
      A_NLOW(2) = 1
      A_NLOW(3) = 2
      A_NLOW(4) = 3
      A_NLOW(5) = 4
      A_NLOW(6) = 1
      A_NLOW(7) = 2
      A_NLOW(8) = 3
      A_NLOW(9) = 4
      A_NLOW(10) = 1
      A_NLOW(11) = 2
      A_NLOW(12) = 3
      A_NLOW(13) = 4
      A_NLOW(14) = 1
      A_NLOW(15) = 2
      A_NLOW(16) = 3
      A_NLOW(17) = 4
      A_NLOW(18) = 1
      A_NLOW(19) = 2
      A_NLOW(20) = 3
      A_NLOW(21) = 4
      A_NLOW(22) = 1
      A_NLOW(23) = 2
      A_NLOW(24) = 3
      A_NLOW(25) = 4
      A_NLOW(26) = 1
      A_NLOW(27) = 2
      A_NLOW(28) = 3
      A_NLOW(29) = 4
      A_NLOW(30) = 1
      A_NLOW(31) = 2
      A_NLOW(32) = 3
      DO 125 IDX_K = 1, 2048
         A_NACUM(IDX_K) = 1
  125 CONTINUE
      A_NACUM(1) = 4
      A_NACUM(2) = 1
      A_NACUM(3) = 2
      A_NACUM(4) = 3
      A_NACUM(5) = 4
      A_NACUM(6) = 1
      A_NACUM(7) = 2
      A_NACUM(8) = 3
      A_NACUM(9) = 4
      A_NACUM(10) = 1
      A_NACUM(11) = 2
      A_NACUM(12) = 3
      A_NACUM(13) = 4
      A_NACUM(14) = 1
      A_NACUM(15) = 2
      A_NACUM(16) = 3
      A_NACUM(17) = 4
      A_NACUM(18) = 1
      A_NACUM(19) = 2
      A_NACUM(20) = 3
      A_NACUM(21) = 4
      A_NACUM(22) = 1
      A_NACUM(23) = 2
      A_NACUM(24) = 3
      A_NACUM(25) = 4
      A_NACUM(26) = 1
      A_NACUM(27) = 2
      A_NACUM(28) = 3
      A_NACUM(29) = 4
      A_NACUM(30) = 1
      A_NACUM(31) = 2
      A_NACUM(32) = 3
      DO 126 IDX_K = 1, 2048
         A_SIZE(IDX_K) = 1
  126 CONTINUE
      A_SIZE(1) = 4
      A_SIZE(2) = 1
      A_SIZE(3) = 2
      A_SIZE(4) = 3
      A_SIZE(5) = 4
      A_SIZE(6) = 1
      A_SIZE(7) = 2
      A_SIZE(8) = 3
      A_SIZE(9) = 4
      A_SIZE(10) = 1
      A_SIZE(11) = 2
      A_SIZE(12) = 3
      A_SIZE(13) = 4
      A_SIZE(14) = 1
      A_SIZE(15) = 2
      A_SIZE(16) = 3
      A_SIZE(17) = 4
      A_SIZE(18) = 1
      A_SIZE(19) = 2
      A_SIZE(20) = 3
      A_SIZE(21) = 4
      A_SIZE(22) = 1
      A_SIZE(23) = 2
      A_SIZE(24) = 3
      A_SIZE(25) = 4
      A_SIZE(26) = 1
      A_SIZE(27) = 2
      A_SIZE(28) = 3
      A_SIZE(29) = 4
      A_SIZE(30) = 1
      A_SIZE(31) = 2
      A_SIZE(32) = 3
      DO 127 IDX_K = 1, 2048
         A_STPT(IDX_K) = 1
  127 CONTINUE
      A_STPT(1) = 4
      A_STPT(2) = 1
      A_STPT(3) = 2
      A_STPT(4) = 3
      A_STPT(5) = 4
      A_STPT(6) = 1
      A_STPT(7) = 2
      A_STPT(8) = 3
      A_STPT(9) = 4
      A_STPT(10) = 1
      A_STPT(11) = 2
      A_STPT(12) = 3
      A_STPT(13) = 4
      A_STPT(14) = 1
      A_STPT(15) = 2
      A_STPT(16) = 3
      A_STPT(17) = 4
      A_STPT(18) = 1
      A_STPT(19) = 2
      A_STPT(20) = 3
      A_STPT(21) = 4
      A_STPT(22) = 1
      A_STPT(23) = 2
      A_STPT(24) = 3
      A_STPT(25) = 4
      A_STPT(26) = 1
      A_STPT(27) = 2
      A_STPT(28) = 3
      A_STPT(29) = 4
      A_STPT(30) = 1
      A_STPT(31) = 2
      A_STPT(32) = 3
      CALL PIKLVL(A_LVLS1, A_LVLS2, A_CCSTOR, A_IDFLT, A_ISDIR, A_XC, A_NHIGH, A_NLOW, A_NACUM, A_SIZE, A_STPT, *128)
      RET_ALT = 0
      GO TO 129
  128 RET_ALT = 1
      GO TO 129
  129 CONTINUE
      WRITE (6, 900) 2
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      DO 130 IDX_K = 1, 2048
         IF (A_LVLS2(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'LVLS2', IDX_K, A_LVLS2(IDX_K)
         END IF
  130 CONTINUE
      WRITE (6, 908) 'ISDIR', 1, A_ISDIR
      DO 131 IDX_K = 1, 2048
         IF (A_NHIGH(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NHIGH', IDX_K, A_NHIGH(IDX_K)
         END IF
  131 CONTINUE
      DO 132 IDX_K = 1, 2048
         IF (A_NLOW(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NLOW', IDX_K, A_NLOW(IDX_K)
         END IF
  132 CONTINUE
      DO 133 IDX_K = 1, 2048
         IF (A_NACUM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NACUM', IDX_K, A_NACUM(IDX_K)
         END IF
  133 CONTINUE
      DO 134 IDX_K = 1, 2048
         IF (A_SIZE(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SIZE', IDX_K, A_SIZE(IDX_K)
         END IF
  134 CONTINUE
      DO 135 IDX_K = 1, 2048
         IF (A_STPT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STPT', IDX_K, A_STPT(IDX_K)
         END IF
  135 CONTINUE
      DO 136 IDX_K = 1, 2048
         IF (CMN_BANDG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDG', IDX_K, CMN_BANDG(IDX_K)
         END IF
  136 CONTINUE
C     ---- CASE 3 ----
      DO 137 IDX_K = 1, 2048
         CMN_BANDG(IDX_K) = 1
  137 CONTINUE
      CMN_BANDG(1) = 4
      CMN_BANDG(2) = 1
      CMN_BANDG(3) = 2
      CMN_BANDG(4) = 3
      CMN_BANDG(5) = 4
      CMN_BANDG(6) = 1
      CMN_BANDG(7) = 2
      CMN_BANDG(8) = 3
      CMN_BANDG(9) = 4
      CMN_BANDG(10) = 1
      CMN_BANDG(11) = 2
      CMN_BANDG(12) = 3
      CMN_BANDG(13) = 4
      CMN_BANDG(14) = 1
      CMN_BANDG(15) = 2
      CMN_BANDG(16) = 3
      DO 138 IDX_K = 1, 2048
         A_LVLS1(IDX_K) = 1
  138 CONTINUE
      A_LVLS1(1) = 3
      A_LVLS1(2) = 4
      A_LVLS1(3) = 1
      A_LVLS1(4) = 2
      A_LVLS1(5) = 3
      A_LVLS1(6) = 4
      A_LVLS1(7) = 1
      A_LVLS1(8) = 2
      A_LVLS1(9) = 3
      A_LVLS1(10) = 4
      A_LVLS1(11) = 1
      A_LVLS1(12) = 2
      A_LVLS1(13) = 3
      A_LVLS1(14) = 4
      A_LVLS1(15) = 1
      A_LVLS1(16) = 2
      A_LVLS1(17) = 3
      A_LVLS1(18) = 4
      A_LVLS1(19) = 1
      A_LVLS1(20) = 2
      A_LVLS1(21) = 3
      A_LVLS1(22) = 4
      A_LVLS1(23) = 1
      A_LVLS1(24) = 2
      A_LVLS1(25) = 3
      A_LVLS1(26) = 4
      A_LVLS1(27) = 1
      A_LVLS1(28) = 2
      A_LVLS1(29) = 3
      A_LVLS1(30) = 4
      A_LVLS1(31) = 1
      A_LVLS1(32) = 2
      DO 139 IDX_K = 1, 2048
         A_LVLS2(IDX_K) = 1
  139 CONTINUE
      A_LVLS2(1) = 3
      A_LVLS2(2) = 4
      A_LVLS2(3) = 1
      A_LVLS2(4) = 2
      A_LVLS2(5) = 3
      A_LVLS2(6) = 4
      A_LVLS2(7) = 1
      A_LVLS2(8) = 2
      A_LVLS2(9) = 3
      A_LVLS2(10) = 4
      A_LVLS2(11) = 1
      A_LVLS2(12) = 2
      A_LVLS2(13) = 3
      A_LVLS2(14) = 4
      A_LVLS2(15) = 1
      A_LVLS2(16) = 2
      A_LVLS2(17) = 3
      A_LVLS2(18) = 4
      A_LVLS2(19) = 1
      A_LVLS2(20) = 2
      A_LVLS2(21) = 3
      A_LVLS2(22) = 4
      A_LVLS2(23) = 1
      A_LVLS2(24) = 2
      A_LVLS2(25) = 3
      A_LVLS2(26) = 4
      A_LVLS2(27) = 1
      A_LVLS2(28) = 2
      A_LVLS2(29) = 3
      A_LVLS2(30) = 4
      A_LVLS2(31) = 1
      A_LVLS2(32) = 2
      DO 140 IDX_K = 1, 2048
         A_CCSTOR(IDX_K) = 1
  140 CONTINUE
      A_CCSTOR(1) = 3
      A_CCSTOR(2) = 4
      A_CCSTOR(3) = 1
      A_CCSTOR(4) = 2
      A_CCSTOR(5) = 3
      A_CCSTOR(6) = 4
      A_CCSTOR(7) = 1
      A_CCSTOR(8) = 2
      A_CCSTOR(9) = 3
      A_CCSTOR(10) = 4
      A_CCSTOR(11) = 1
      A_CCSTOR(12) = 2
      A_CCSTOR(13) = 3
      A_CCSTOR(14) = 4
      A_CCSTOR(15) = 1
      A_CCSTOR(16) = 2
      A_CCSTOR(17) = 3
      A_CCSTOR(18) = 4
      A_CCSTOR(19) = 1
      A_CCSTOR(20) = 2
      A_CCSTOR(21) = 3
      A_CCSTOR(22) = 4
      A_CCSTOR(23) = 1
      A_CCSTOR(24) = 2
      A_CCSTOR(25) = 3
      A_CCSTOR(26) = 4
      A_CCSTOR(27) = 1
      A_CCSTOR(28) = 2
      A_CCSTOR(29) = 3
      A_CCSTOR(30) = 4
      A_CCSTOR(31) = 1
      A_CCSTOR(32) = 2
      A_IDFLT = 3
      A_ISDIR = 1
      A_XC = 3
      DO 141 IDX_K = 1, 2048
         A_NHIGH(IDX_K) = 1
  141 CONTINUE
      A_NHIGH(1) = 3
      A_NHIGH(2) = 4
      A_NHIGH(3) = 1
      A_NHIGH(4) = 2
      A_NHIGH(5) = 3
      A_NHIGH(6) = 4
      A_NHIGH(7) = 1
      A_NHIGH(8) = 2
      A_NHIGH(9) = 3
      A_NHIGH(10) = 4
      A_NHIGH(11) = 1
      A_NHIGH(12) = 2
      A_NHIGH(13) = 3
      A_NHIGH(14) = 4
      A_NHIGH(15) = 1
      A_NHIGH(16) = 2
      A_NHIGH(17) = 3
      A_NHIGH(18) = 4
      A_NHIGH(19) = 1
      A_NHIGH(20) = 2
      A_NHIGH(21) = 3
      A_NHIGH(22) = 4
      A_NHIGH(23) = 1
      A_NHIGH(24) = 2
      A_NHIGH(25) = 3
      A_NHIGH(26) = 4
      A_NHIGH(27) = 1
      A_NHIGH(28) = 2
      A_NHIGH(29) = 3
      A_NHIGH(30) = 4
      A_NHIGH(31) = 1
      A_NHIGH(32) = 2
      DO 142 IDX_K = 1, 2048
         A_NLOW(IDX_K) = 1
  142 CONTINUE
      A_NLOW(1) = 3
      A_NLOW(2) = 4
      A_NLOW(3) = 1
      A_NLOW(4) = 2
      A_NLOW(5) = 3
      A_NLOW(6) = 4
      A_NLOW(7) = 1
      A_NLOW(8) = 2
      A_NLOW(9) = 3
      A_NLOW(10) = 4
      A_NLOW(11) = 1
      A_NLOW(12) = 2
      A_NLOW(13) = 3
      A_NLOW(14) = 4
      A_NLOW(15) = 1
      A_NLOW(16) = 2
      A_NLOW(17) = 3
      A_NLOW(18) = 4
      A_NLOW(19) = 1
      A_NLOW(20) = 2
      A_NLOW(21) = 3
      A_NLOW(22) = 4
      A_NLOW(23) = 1
      A_NLOW(24) = 2
      A_NLOW(25) = 3
      A_NLOW(26) = 4
      A_NLOW(27) = 1
      A_NLOW(28) = 2
      A_NLOW(29) = 3
      A_NLOW(30) = 4
      A_NLOW(31) = 1
      A_NLOW(32) = 2
      DO 143 IDX_K = 1, 2048
         A_NACUM(IDX_K) = 1
  143 CONTINUE
      A_NACUM(1) = 3
      A_NACUM(2) = 4
      A_NACUM(3) = 1
      A_NACUM(4) = 2
      A_NACUM(5) = 3
      A_NACUM(6) = 4
      A_NACUM(7) = 1
      A_NACUM(8) = 2
      A_NACUM(9) = 3
      A_NACUM(10) = 4
      A_NACUM(11) = 1
      A_NACUM(12) = 2
      A_NACUM(13) = 3
      A_NACUM(14) = 4
      A_NACUM(15) = 1
      A_NACUM(16) = 2
      A_NACUM(17) = 3
      A_NACUM(18) = 4
      A_NACUM(19) = 1
      A_NACUM(20) = 2
      A_NACUM(21) = 3
      A_NACUM(22) = 4
      A_NACUM(23) = 1
      A_NACUM(24) = 2
      A_NACUM(25) = 3
      A_NACUM(26) = 4
      A_NACUM(27) = 1
      A_NACUM(28) = 2
      A_NACUM(29) = 3
      A_NACUM(30) = 4
      A_NACUM(31) = 1
      A_NACUM(32) = 2
      DO 144 IDX_K = 1, 2048
         A_SIZE(IDX_K) = 1
  144 CONTINUE
      A_SIZE(1) = 3
      A_SIZE(2) = 4
      A_SIZE(3) = 1
      A_SIZE(4) = 2
      A_SIZE(5) = 3
      A_SIZE(6) = 4
      A_SIZE(7) = 1
      A_SIZE(8) = 2
      A_SIZE(9) = 3
      A_SIZE(10) = 4
      A_SIZE(11) = 1
      A_SIZE(12) = 2
      A_SIZE(13) = 3
      A_SIZE(14) = 4
      A_SIZE(15) = 1
      A_SIZE(16) = 2
      A_SIZE(17) = 3
      A_SIZE(18) = 4
      A_SIZE(19) = 1
      A_SIZE(20) = 2
      A_SIZE(21) = 3
      A_SIZE(22) = 4
      A_SIZE(23) = 1
      A_SIZE(24) = 2
      A_SIZE(25) = 3
      A_SIZE(26) = 4
      A_SIZE(27) = 1
      A_SIZE(28) = 2
      A_SIZE(29) = 3
      A_SIZE(30) = 4
      A_SIZE(31) = 1
      A_SIZE(32) = 2
      DO 145 IDX_K = 1, 2048
         A_STPT(IDX_K) = 1
  145 CONTINUE
      A_STPT(1) = 3
      A_STPT(2) = 4
      A_STPT(3) = 1
      A_STPT(4) = 2
      A_STPT(5) = 3
      A_STPT(6) = 4
      A_STPT(7) = 1
      A_STPT(8) = 2
      A_STPT(9) = 3
      A_STPT(10) = 4
      A_STPT(11) = 1
      A_STPT(12) = 2
      A_STPT(13) = 3
      A_STPT(14) = 4
      A_STPT(15) = 1
      A_STPT(16) = 2
      A_STPT(17) = 3
      A_STPT(18) = 4
      A_STPT(19) = 1
      A_STPT(20) = 2
      A_STPT(21) = 3
      A_STPT(22) = 4
      A_STPT(23) = 1
      A_STPT(24) = 2
      A_STPT(25) = 3
      A_STPT(26) = 4
      A_STPT(27) = 1
      A_STPT(28) = 2
      A_STPT(29) = 3
      A_STPT(30) = 4
      A_STPT(31) = 1
      A_STPT(32) = 2
      CALL PIKLVL(A_LVLS1, A_LVLS2, A_CCSTOR, A_IDFLT, A_ISDIR, A_XC, A_NHIGH, A_NLOW, A_NACUM, A_SIZE, A_STPT, *146)
      RET_ALT = 0
      GO TO 147
  146 RET_ALT = 1
      GO TO 147
  147 CONTINUE
      WRITE (6, 900) 3
      WRITE (6, 908) 'ALTRET', 1, RET_ALT
      DO 148 IDX_K = 1, 2048
         IF (A_LVLS2(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'LVLS2', IDX_K, A_LVLS2(IDX_K)
         END IF
  148 CONTINUE
      WRITE (6, 908) 'ISDIR', 1, A_ISDIR
      DO 149 IDX_K = 1, 2048
         IF (A_NHIGH(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NHIGH', IDX_K, A_NHIGH(IDX_K)
         END IF
  149 CONTINUE
      DO 150 IDX_K = 1, 2048
         IF (A_NLOW(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NLOW', IDX_K, A_NLOW(IDX_K)
         END IF
  150 CONTINUE
      DO 151 IDX_K = 1, 2048
         IF (A_NACUM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NACUM', IDX_K, A_NACUM(IDX_K)
         END IF
  151 CONTINUE
      DO 152 IDX_K = 1, 2048
         IF (A_SIZE(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SIZE', IDX_K, A_SIZE(IDX_K)
         END IF
  152 CONTINUE
      DO 153 IDX_K = 1, 2048
         IF (A_STPT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STPT', IDX_K, A_STPT(IDX_K)
         END IF
  153 CONTINUE
      DO 154 IDX_K = 1, 2048
         IF (CMN_BANDG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDG', IDX_K, CMN_BANDG(IDX_K)
         END IF
  154 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
