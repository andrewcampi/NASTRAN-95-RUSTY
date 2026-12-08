      PROGRAM RSETDR
C     Auto-generated bit-exact parity driver for RSETUP (Rusty Etch).
      INTEGER CMN_BANDB(2048)
      COMMON /BANDB/ CMN_BANDB
      INTEGER CMN_BANDG(2048)
      COMMON /BANDG/ CMN_BANDG
      INTEGER A_LVL(2048)
      INTEGER A_LVLS1(2048)
      INTEGER A_LVLS2(2048)
      INTEGER A_NACUM(2048)
      INTEGER A_IDIM
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_BANDB(IDX_K) = 0
  101 CONTINUE
      CMN_BANDB(1) = 1
      CMN_BANDB(2) = 2
      CMN_BANDB(3) = 3
      CMN_BANDB(4) = 4
      CMN_BANDB(5) = 5
      CMN_BANDB(6) = 6
      CMN_BANDB(7) = 0
      CMN_BANDB(8) = 1
      CMN_BANDB(9) = 2
      CMN_BANDB(10) = 3
      CMN_BANDB(11) = 4
      CMN_BANDB(12) = 5
      CMN_BANDB(13) = 6
      CMN_BANDB(14) = 0
      CMN_BANDB(15) = 1
      CMN_BANDB(16) = 2
      DO 102 IDX_K = 1, 2048
         CMN_BANDG(IDX_K) = 0
  102 CONTINUE
      CMN_BANDG(1) = 1
      CMN_BANDG(2) = 2
      CMN_BANDG(3) = 3
      CMN_BANDG(4) = 4
      CMN_BANDG(5) = 5
      CMN_BANDG(6) = 6
      CMN_BANDG(7) = 0
      CMN_BANDG(8) = 1
      CMN_BANDG(9) = 2
      CMN_BANDG(10) = 3
      CMN_BANDG(11) = 4
      CMN_BANDG(12) = 5
      CMN_BANDG(13) = 6
      CMN_BANDG(14) = 0
      CMN_BANDG(15) = 1
      CMN_BANDG(16) = 2
      DO 103 IDX_K = 1, 2048
         A_LVL(IDX_K) = 0
  103 CONTINUE
      A_LVL(1) = 8
      A_LVL(2) = 11
      A_LVL(3) = 10
      A_LVL(4) = -4
      A_LVL(5) = 0
      A_LVL(6) = 9
      A_LVL(7) = 6
      A_LVL(8) = -5
      A_LVL(9) = 20
      A_LVL(10) = 10
      A_LVL(11) = 19
      A_LVL(12) = 17
      A_LVL(13) = 8
      A_LVL(14) = 0
      A_LVL(15) = -8
      A_LVL(16) = 3
      A_LVL(17) = 11
      A_LVL(18) = -9
      A_LVL(19) = -1
      A_LVL(20) = 2
      A_LVL(21) = -7
      A_LVL(22) = -2
      A_LVL(23) = 20
      A_LVL(24) = 10
      A_LVL(25) = 8
      A_LVL(26) = 10
      A_LVL(27) = -7
      A_LVL(28) = 2
      A_LVL(29) = -10
      A_LVL(30) = 5
      A_LVL(31) = 13
      A_LVL(32) = 4
      DO 104 IDX_K = 1, 2048
         A_LVLS1(IDX_K) = 0
  104 CONTINUE
      A_LVLS1(1) = 0
      A_LVLS1(2) = 10
      A_LVLS1(3) = 9
      A_LVLS1(4) = 3
      A_LVLS1(5) = 17
      A_LVLS1(6) = 1
      A_LVLS1(7) = -10
      A_LVLS1(8) = -10
      A_LVLS1(9) = 4
      A_LVLS1(10) = 2
      A_LVLS1(11) = 8
      A_LVLS1(12) = 6
      A_LVLS1(13) = -9
      A_LVLS1(14) = -2
      A_LVLS1(15) = -5
      A_LVLS1(16) = 20
      A_LVLS1(17) = 9
      A_LVLS1(18) = 3
      A_LVLS1(19) = 13
      A_LVLS1(20) = 1
      A_LVLS1(21) = -6
      A_LVLS1(22) = -1
      A_LVLS1(23) = 7
      A_LVLS1(24) = 13
      A_LVLS1(25) = 0
      A_LVLS1(26) = 16
      A_LVLS1(27) = 12
      A_LVLS1(28) = 15
      A_LVLS1(29) = 4
      A_LVLS1(30) = -5
      A_LVLS1(31) = -10
      A_LVLS1(32) = -10
      DO 105 IDX_K = 1, 2048
         A_LVLS2(IDX_K) = 0
  105 CONTINUE
      A_LVLS2(1) = 12
      A_LVLS2(2) = 4
      A_LVLS2(3) = 12
      A_LVLS2(4) = 14
      A_LVLS2(5) = 9
      A_LVLS2(6) = -6
      A_LVLS2(7) = 17
      A_LVLS2(8) = 3
      A_LVLS2(9) = 18
      A_LVLS2(10) = 12
      A_LVLS2(11) = -2
      A_LVLS2(12) = 13
      A_LVLS2(13) = 20
      A_LVLS2(14) = -7
      A_LVLS2(15) = -5
      A_LVLS2(16) = 0
      A_LVLS2(17) = 7
      A_LVLS2(18) = -3
      A_LVLS2(19) = 1
      A_LVLS2(20) = 15
      A_LVLS2(21) = -7
      A_LVLS2(22) = 2
      A_LVLS2(23) = -5
      A_LVLS2(24) = 19
      A_LVLS2(25) = 8
      A_LVLS2(26) = -1
      A_LVLS2(27) = 1
      A_LVLS2(28) = 7
      A_LVLS2(29) = 5
      A_LVLS2(30) = -1
      A_LVLS2(31) = -1
      A_LVLS2(32) = 6
      DO 106 IDX_K = 1, 2048
         A_NACUM(IDX_K) = 0
  106 CONTINUE
      A_NACUM(1) = -7
      A_NACUM(2) = -5
      A_NACUM(3) = 14
      A_NACUM(4) = 11
      A_NACUM(5) = 10
      A_NACUM(6) = 5
      A_NACUM(7) = 18
      A_NACUM(8) = -1
      A_NACUM(9) = 4
      A_NACUM(10) = 8
      A_NACUM(11) = -6
      A_NACUM(12) = -7
      A_NACUM(13) = 10
      A_NACUM(14) = 8
      A_NACUM(15) = 1
      A_NACUM(16) = 11
      A_NACUM(17) = 20
      A_NACUM(18) = 14
      A_NACUM(19) = 1
      A_NACUM(20) = -6
      A_NACUM(21) = -3
      A_NACUM(22) = 19
      A_NACUM(23) = 10
      A_NACUM(24) = -6
      A_NACUM(25) = -3
      A_NACUM(26) = 7
      A_NACUM(27) = 1
      A_NACUM(28) = 3
      A_NACUM(29) = -6
      A_NACUM(30) = 20
      A_NACUM(31) = 10
      A_NACUM(32) = 16
      A_IDIM = 2
      CALL RSETUP(A_LVL, A_LVLS1, A_LVLS2, A_NACUM, A_IDIM)
      WRITE (6, 900) 1
      DO 107 IDX_K = 1, 2048
         IF (A_LVL(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'LVL', IDX_K, A_LVL(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (A_LVLS2(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'LVLS2', IDX_K, A_LVLS2(IDX_K)
         END IF
  108 CONTINUE
      DO 109 IDX_K = 1, 2048
         IF (A_NACUM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NACUM', IDX_K, A_NACUM(IDX_K)
         END IF
  109 CONTINUE
      DO 110 IDX_K = 1, 2048
         IF (CMN_BANDB(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDB', IDX_K, CMN_BANDB(IDX_K)
         END IF
  110 CONTINUE
      DO 111 IDX_K = 1, 2048
         IF (CMN_BANDG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDG', IDX_K, CMN_BANDG(IDX_K)
         END IF
  111 CONTINUE
C     ---- CASE 2 ----
      DO 112 IDX_K = 1, 2048
         CMN_BANDB(IDX_K) = 0
  112 CONTINUE
      CMN_BANDB(1) = 4
      CMN_BANDB(2) = 5
      CMN_BANDB(3) = 6
      CMN_BANDB(4) = 0
      CMN_BANDB(5) = 1
      CMN_BANDB(6) = 2
      CMN_BANDB(7) = 3
      CMN_BANDB(8) = 4
      CMN_BANDB(9) = 5
      CMN_BANDB(10) = 6
      CMN_BANDB(11) = 0
      CMN_BANDB(12) = 1
      CMN_BANDB(13) = 2
      CMN_BANDB(14) = 3
      CMN_BANDB(15) = 4
      CMN_BANDB(16) = 5
      DO 113 IDX_K = 1, 2048
         CMN_BANDG(IDX_K) = 0
  113 CONTINUE
      CMN_BANDG(1) = 4
      CMN_BANDG(2) = 5
      CMN_BANDG(3) = 6
      CMN_BANDG(4) = 0
      CMN_BANDG(5) = 1
      CMN_BANDG(6) = 2
      CMN_BANDG(7) = 3
      CMN_BANDG(8) = 4
      CMN_BANDG(9) = 5
      CMN_BANDG(10) = 6
      CMN_BANDG(11) = 0
      CMN_BANDG(12) = 1
      CMN_BANDG(13) = 2
      CMN_BANDG(14) = 3
      CMN_BANDG(15) = 4
      CMN_BANDG(16) = 5
      DO 114 IDX_K = 1, 2048
         A_LVL(IDX_K) = 0
  114 CONTINUE
      A_LVL(1) = 5
      A_LVL(2) = 16
      A_LVL(3) = 11
      A_LVL(4) = -3
      A_LVL(5) = -1
      A_LVL(6) = 14
      A_LVL(7) = -5
      A_LVL(8) = 16
      A_LVL(9) = 7
      A_LVL(10) = 10
      A_LVL(11) = 8
      A_LVL(12) = -6
      A_LVL(13) = 8
      A_LVL(14) = -8
      A_LVL(15) = 1
      A_LVL(16) = 19
      A_LVL(17) = -10
      A_LVL(18) = 4
      A_LVL(19) = 18
      A_LVL(20) = 14
      A_LVL(21) = 4
      A_LVL(22) = 6
      A_LVL(23) = 11
      A_LVL(24) = -4
      A_LVL(25) = -4
      A_LVL(26) = -7
      A_LVL(27) = -4
      A_LVL(28) = 1
      A_LVL(29) = -2
      A_LVL(30) = -2
      A_LVL(31) = 5
      A_LVL(32) = -5
      DO 115 IDX_K = 1, 2048
         A_LVLS1(IDX_K) = 0
  115 CONTINUE
      A_LVLS1(1) = 2
      A_LVLS1(2) = 5
      A_LVLS1(3) = 10
      A_LVLS1(4) = 10
      A_LVLS1(5) = -9
      A_LVLS1(6) = -8
      A_LVLS1(7) = -9
      A_LVLS1(8) = -4
      A_LVLS1(9) = 15
      A_LVLS1(10) = 14
      A_LVLS1(11) = 4
      A_LVLS1(12) = -7
      A_LVLS1(13) = -4
      A_LVLS1(14) = 7
      A_LVLS1(15) = -9
      A_LVLS1(16) = 14
      A_LVLS1(17) = 4
      A_LVLS1(18) = 18
      A_LVLS1(19) = -5
      A_LVLS1(20) = 9
      A_LVLS1(21) = 0
      A_LVLS1(22) = -2
      A_LVLS1(23) = 7
      A_LVLS1(24) = -1
      A_LVLS1(25) = 12
      A_LVLS1(26) = -4
      A_LVLS1(27) = 12
      A_LVLS1(28) = 1
      A_LVLS1(29) = -6
      A_LVLS1(30) = 12
      A_LVLS1(31) = -8
      A_LVLS1(32) = 13
      DO 116 IDX_K = 1, 2048
         A_LVLS2(IDX_K) = 0
  116 CONTINUE
      A_LVLS2(1) = -7
      A_LVLS2(2) = -1
      A_LVLS2(3) = 10
      A_LVLS2(4) = 19
      A_LVLS2(5) = 20
      A_LVLS2(6) = 7
      A_LVLS2(7) = 8
      A_LVLS2(8) = 7
      A_LVLS2(9) = 11
      A_LVLS2(10) = 5
      A_LVLS2(11) = -2
      A_LVLS2(12) = 8
      A_LVLS2(13) = -6
      A_LVLS2(14) = -7
      A_LVLS2(15) = 18
      A_LVLS2(16) = 9
      A_LVLS2(17) = -2
      A_LVLS2(18) = -4
      A_LVLS2(19) = 3
      A_LVLS2(20) = -9
      A_LVLS2(21) = -4
      A_LVLS2(22) = -1
      A_LVLS2(23) = -10
      A_LVLS2(24) = 6
      A_LVLS2(25) = -3
      A_LVLS2(26) = 12
      A_LVLS2(27) = -8
      A_LVLS2(28) = 16
      A_LVLS2(29) = -8
      A_LVLS2(30) = 12
      A_LVLS2(31) = -7
      A_LVLS2(32) = -8
      DO 117 IDX_K = 1, 2048
         A_NACUM(IDX_K) = 0
  117 CONTINUE
      A_NACUM(1) = -6
      A_NACUM(2) = 18
      A_NACUM(3) = 6
      A_NACUM(4) = 7
      A_NACUM(5) = 19
      A_NACUM(6) = -2
      A_NACUM(7) = -2
      A_NACUM(8) = -2
      A_NACUM(9) = 19
      A_NACUM(10) = 12
      A_NACUM(11) = 13
      A_NACUM(12) = -5
      A_NACUM(13) = 1
      A_NACUM(14) = -3
      A_NACUM(15) = 15
      A_NACUM(16) = 17
      A_NACUM(17) = -1
      A_NACUM(18) = -8
      A_NACUM(19) = -7
      A_NACUM(20) = 1
      A_NACUM(21) = 14
      A_NACUM(22) = 19
      A_NACUM(23) = 5
      A_NACUM(24) = 1
      A_NACUM(25) = 10
      A_NACUM(26) = 3
      A_NACUM(27) = 3
      A_NACUM(28) = 1
      A_NACUM(29) = -1
      A_NACUM(30) = 8
      A_NACUM(31) = 15
      A_NACUM(32) = -10
      A_IDIM = 1
      CALL RSETUP(A_LVL, A_LVLS1, A_LVLS2, A_NACUM, A_IDIM)
      WRITE (6, 900) 2
      DO 118 IDX_K = 1, 2048
         IF (A_LVL(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'LVL', IDX_K, A_LVL(IDX_K)
         END IF
  118 CONTINUE
      DO 119 IDX_K = 1, 2048
         IF (A_LVLS2(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'LVLS2', IDX_K, A_LVLS2(IDX_K)
         END IF
  119 CONTINUE
      DO 120 IDX_K = 1, 2048
         IF (A_NACUM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NACUM', IDX_K, A_NACUM(IDX_K)
         END IF
  120 CONTINUE
      DO 121 IDX_K = 1, 2048
         IF (CMN_BANDB(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDB', IDX_K, CMN_BANDB(IDX_K)
         END IF
  121 CONTINUE
      DO 122 IDX_K = 1, 2048
         IF (CMN_BANDG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDG', IDX_K, CMN_BANDG(IDX_K)
         END IF
  122 CONTINUE
C     ---- CASE 3 ----
      DO 123 IDX_K = 1, 2048
         CMN_BANDB(IDX_K) = 0
  123 CONTINUE
      CMN_BANDB(1) = 0
      CMN_BANDB(2) = 1
      CMN_BANDB(3) = 2
      CMN_BANDB(4) = 3
      CMN_BANDB(5) = 4
      CMN_BANDB(6) = 5
      CMN_BANDB(7) = 6
      CMN_BANDB(8) = 0
      CMN_BANDB(9) = 1
      CMN_BANDB(10) = 2
      CMN_BANDB(11) = 3
      CMN_BANDB(12) = 4
      CMN_BANDB(13) = 5
      CMN_BANDB(14) = 6
      CMN_BANDB(15) = 0
      CMN_BANDB(16) = 1
      DO 124 IDX_K = 1, 2048
         CMN_BANDG(IDX_K) = 0
  124 CONTINUE
      CMN_BANDG(1) = 0
      CMN_BANDG(2) = 1
      CMN_BANDG(3) = 2
      CMN_BANDG(4) = 3
      CMN_BANDG(5) = 4
      CMN_BANDG(6) = 5
      CMN_BANDG(7) = 6
      CMN_BANDG(8) = 0
      CMN_BANDG(9) = 1
      CMN_BANDG(10) = 2
      CMN_BANDG(11) = 3
      CMN_BANDG(12) = 4
      CMN_BANDG(13) = 5
      CMN_BANDG(14) = 6
      CMN_BANDG(15) = 0
      CMN_BANDG(16) = 1
      DO 125 IDX_K = 1, 2048
         A_LVL(IDX_K) = 0
  125 CONTINUE
      A_LVL(1) = 19
      A_LVL(2) = 10
      A_LVL(3) = 5
      A_LVL(4) = -7
      A_LVL(5) = 16
      A_LVL(6) = 16
      A_LVL(7) = -1
      A_LVL(8) = 11
      A_LVL(9) = -3
      A_LVL(10) = 20
      A_LVL(11) = 11
      A_LVL(12) = -5
      A_LVL(13) = -8
      A_LVL(14) = 10
      A_LVL(15) = 8
      A_LVL(16) = 2
      A_LVL(17) = -9
      A_LVL(18) = -10
      A_LVL(19) = -2
      A_LVL(20) = 17
      A_LVL(21) = 12
      A_LVL(22) = 4
      A_LVL(23) = 16
      A_LVL(24) = 17
      A_LVL(25) = 6
      A_LVL(26) = 7
      A_LVL(27) = 14
      A_LVL(28) = -7
      A_LVL(29) = -7
      A_LVL(30) = -3
      A_LVL(31) = 15
      A_LVL(32) = -6
      DO 126 IDX_K = 1, 2048
         A_LVLS1(IDX_K) = 0
  126 CONTINUE
      A_LVLS1(1) = -10
      A_LVLS1(2) = -6
      A_LVLS1(3) = 3
      A_LVLS1(4) = -4
      A_LVLS1(5) = 12
      A_LVLS1(6) = -2
      A_LVLS1(7) = -1
      A_LVLS1(8) = 10
      A_LVLS1(9) = -1
      A_LVLS1(10) = 8
      A_LVLS1(11) = 5
      A_LVLS1(12) = 13
      A_LVLS1(13) = 4
      A_LVLS1(14) = -7
      A_LVLS1(15) = -5
      A_LVLS1(16) = -3
      A_LVLS1(17) = -1
      A_LVLS1(18) = -3
      A_LVLS1(19) = 7
      A_LVLS1(20) = 10
      A_LVLS1(21) = 0
      A_LVLS1(22) = -7
      A_LVLS1(23) = 20
      A_LVLS1(24) = 17
      A_LVLS1(25) = -2
      A_LVLS1(26) = 9
      A_LVLS1(27) = -5
      A_LVLS1(28) = 3
      A_LVLS1(29) = 9
      A_LVLS1(30) = 11
      A_LVLS1(31) = 14
      A_LVLS1(32) = 17
      DO 127 IDX_K = 1, 2048
         A_LVLS2(IDX_K) = 0
  127 CONTINUE
      A_LVLS2(1) = 15
      A_LVLS2(2) = 20
      A_LVLS2(3) = 5
      A_LVLS2(4) = -6
      A_LVLS2(5) = 11
      A_LVLS2(6) = -7
      A_LVLS2(7) = 14
      A_LVLS2(8) = -1
      A_LVLS2(9) = 20
      A_LVLS2(10) = 11
      A_LVLS2(11) = -10
      A_LVLS2(12) = 19
      A_LVLS2(13) = 8
      A_LVLS2(14) = -7
      A_LVLS2(15) = -9
      A_LVLS2(16) = -10
      A_LVLS2(17) = 1
      A_LVLS2(18) = 8
      A_LVLS2(19) = 15
      A_LVLS2(20) = -10
      A_LVLS2(21) = 6
      A_LVLS2(22) = 1
      A_LVLS2(23) = -10
      A_LVLS2(24) = -10
      A_LVLS2(25) = -2
      A_LVLS2(26) = -4
      A_LVLS2(27) = 15
      A_LVLS2(28) = 3
      A_LVLS2(29) = -6
      A_LVLS2(30) = -8
      A_LVLS2(31) = -4
      A_LVLS2(32) = 0
      DO 128 IDX_K = 1, 2048
         A_NACUM(IDX_K) = 0
  128 CONTINUE
      A_NACUM(1) = 17
      A_NACUM(2) = 19
      A_NACUM(3) = -7
      A_NACUM(4) = -8
      A_NACUM(5) = 18
      A_NACUM(6) = 3
      A_NACUM(7) = 2
      A_NACUM(8) = -2
      A_NACUM(9) = 2
      A_NACUM(10) = 15
      A_NACUM(11) = 13
      A_NACUM(12) = 13
      A_NACUM(13) = -3
      A_NACUM(14) = 6
      A_NACUM(15) = -4
      A_NACUM(16) = 1
      A_NACUM(17) = -2
      A_NACUM(18) = -1
      A_NACUM(19) = 10
      A_NACUM(20) = 0
      A_NACUM(21) = 3
      A_NACUM(22) = -7
      A_NACUM(23) = 1
      A_NACUM(24) = 10
      A_NACUM(25) = 19
      A_NACUM(26) = -6
      A_NACUM(27) = -7
      A_NACUM(28) = 6
      A_NACUM(29) = 5
      A_NACUM(30) = 4
      A_NACUM(31) = -5
      A_NACUM(32) = 18
      A_IDIM = 3
      CALL RSETUP(A_LVL, A_LVLS1, A_LVLS2, A_NACUM, A_IDIM)
      WRITE (6, 900) 3
      DO 129 IDX_K = 1, 2048
         IF (A_LVL(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'LVL', IDX_K, A_LVL(IDX_K)
         END IF
  129 CONTINUE
      DO 130 IDX_K = 1, 2048
         IF (A_LVLS2(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'LVLS2', IDX_K, A_LVLS2(IDX_K)
         END IF
  130 CONTINUE
      DO 131 IDX_K = 1, 2048
         IF (A_NACUM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NACUM', IDX_K, A_NACUM(IDX_K)
         END IF
  131 CONTINUE
      DO 132 IDX_K = 1, 2048
         IF (CMN_BANDB(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDB', IDX_K, CMN_BANDB(IDX_K)
         END IF
  132 CONTINUE
      DO 133 IDX_K = 1, 2048
         IF (CMN_BANDG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDG', IDX_K, CMN_BANDG(IDX_K)
         END IF
  133 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
