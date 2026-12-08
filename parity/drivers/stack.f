      PROGRAM STACDR
C     Auto-generated bit-exact parity driver for STACK (Rusty Etch).
      INTEGER CMN_BANDD(2048)
      COMMON /BANDD/ CMN_BANDD
      INTEGER CMN_BANDS(2048)
      COMMON /BANDS/ CMN_BANDS
      INTEGER A_IDEG(2048)
      INTEGER A_NEW(2048)
      INTEGER A_ILD(2048)
      INTEGER A_IW(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_BANDD(IDX_K) = 0
  101 CONTINUE
      CMN_BANDD(1) = 2
      CMN_BANDD(2) = 3
      CMN_BANDD(3) = 4
      CMN_BANDD(4) = 1
      CMN_BANDD(5) = 2
      CMN_BANDD(6) = 3
      CMN_BANDD(7) = 4
      CMN_BANDD(8) = 1
      CMN_BANDD(9) = 2
      CMN_BANDD(10) = 3
      CMN_BANDD(11) = 4
      CMN_BANDD(12) = 1
      CMN_BANDD(13) = 2
      CMN_BANDD(14) = 3
      CMN_BANDD(15) = 4
      CMN_BANDD(16) = 1
      DO 102 IDX_K = 1, 2048
         CMN_BANDS(IDX_K) = 0
  102 CONTINUE
      CMN_BANDS(1) = 2
      CMN_BANDS(2) = 3
      CMN_BANDS(3) = 4
      CMN_BANDS(4) = 1
      CMN_BANDS(5) = 2
      CMN_BANDS(6) = 3
      CMN_BANDS(7) = 4
      CMN_BANDS(8) = 1
      CMN_BANDS(9) = 2
      CMN_BANDS(10) = 3
      CMN_BANDS(11) = 4
      CMN_BANDS(12) = 1
      CMN_BANDS(13) = 2
      CMN_BANDS(14) = 3
      CMN_BANDS(15) = 4
      CMN_BANDS(16) = 1
      DO 103 IDX_K = 1, 2048
         A_IDEG(IDX_K) = 0
  103 CONTINUE
      A_IDEG(1) = 1
      A_IDEG(2) = 2
      A_IDEG(3) = 3
      A_IDEG(4) = 4
      A_IDEG(5) = 1
      A_IDEG(6) = 2
      A_IDEG(7) = 3
      A_IDEG(8) = 4
      A_IDEG(9) = 1
      A_IDEG(10) = 2
      A_IDEG(11) = 3
      A_IDEG(12) = 4
      A_IDEG(13) = 1
      A_IDEG(14) = 2
      A_IDEG(15) = 3
      A_IDEG(16) = 4
      A_IDEG(17) = 1
      A_IDEG(18) = 2
      A_IDEG(19) = 3
      A_IDEG(20) = 4
      A_IDEG(21) = 1
      A_IDEG(22) = 2
      A_IDEG(23) = 3
      A_IDEG(24) = 4
      A_IDEG(25) = 1
      A_IDEG(26) = 2
      A_IDEG(27) = 3
      A_IDEG(28) = 4
      A_IDEG(29) = 1
      A_IDEG(30) = 2
      A_IDEG(31) = 3
      A_IDEG(32) = 4
      DO 104 IDX_K = 1, 2048
         A_NEW(IDX_K) = 0
  104 CONTINUE
      A_NEW(1) = 1
      A_NEW(2) = 2
      A_NEW(3) = 3
      A_NEW(4) = 4
      A_NEW(5) = 1
      A_NEW(6) = 2
      A_NEW(7) = 3
      A_NEW(8) = 4
      A_NEW(9) = 1
      A_NEW(10) = 2
      A_NEW(11) = 3
      A_NEW(12) = 4
      A_NEW(13) = 1
      A_NEW(14) = 2
      A_NEW(15) = 3
      A_NEW(16) = 4
      A_NEW(17) = 1
      A_NEW(18) = 2
      A_NEW(19) = 3
      A_NEW(20) = 4
      A_NEW(21) = 1
      A_NEW(22) = 2
      A_NEW(23) = 3
      A_NEW(24) = 4
      A_NEW(25) = 1
      A_NEW(26) = 2
      A_NEW(27) = 3
      A_NEW(28) = 4
      A_NEW(29) = 1
      A_NEW(30) = 2
      A_NEW(31) = 3
      A_NEW(32) = 4
      DO 105 IDX_K = 1, 2048
         A_ILD(IDX_K) = 0
  105 CONTINUE
      A_ILD(1) = 1
      A_ILD(2) = 2
      A_ILD(3) = 3
      A_ILD(4) = 4
      A_ILD(5) = 1
      A_ILD(6) = 2
      A_ILD(7) = 3
      A_ILD(8) = 4
      A_ILD(9) = 1
      A_ILD(10) = 2
      A_ILD(11) = 3
      A_ILD(12) = 4
      A_ILD(13) = 1
      A_ILD(14) = 2
      A_ILD(15) = 3
      A_ILD(16) = 4
      A_ILD(17) = 1
      A_ILD(18) = 2
      A_ILD(19) = 3
      A_ILD(20) = 4
      A_ILD(21) = 1
      A_ILD(22) = 2
      A_ILD(23) = 3
      A_ILD(24) = 4
      A_ILD(25) = 1
      A_ILD(26) = 2
      A_ILD(27) = 3
      A_ILD(28) = 4
      A_ILD(29) = 1
      A_ILD(30) = 2
      A_ILD(31) = 3
      A_ILD(32) = 4
      DO 106 IDX_K = 1, 2048
         A_IW(IDX_K) = 0
  106 CONTINUE
      A_IW(1) = 1
      A_IW(2) = 2
      A_IW(3) = 3
      A_IW(4) = 4
      A_IW(5) = 1
      A_IW(6) = 2
      A_IW(7) = 3
      A_IW(8) = 4
      A_IW(9) = 1
      A_IW(10) = 2
      A_IW(11) = 3
      A_IW(12) = 4
      A_IW(13) = 1
      A_IW(14) = 2
      A_IW(15) = 3
      A_IW(16) = 4
      A_IW(17) = 1
      A_IW(18) = 2
      A_IW(19) = 3
      A_IW(20) = 4
      A_IW(21) = 1
      A_IW(22) = 2
      A_IW(23) = 3
      A_IW(24) = 4
      A_IW(25) = 1
      A_IW(26) = 2
      A_IW(27) = 3
      A_IW(28) = 4
      A_IW(29) = 1
      A_IW(30) = 2
      A_IW(31) = 3
      A_IW(32) = 4
      CALL STACK(A_IDEG, A_NEW, A_ILD, A_IW)
      WRITE (6, 900) 1
      DO 107 IDX_K = 1, 2048
         IF (A_NEW(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NEW', IDX_K, A_NEW(IDX_K)
         END IF
  107 CONTINUE
      DO 108 IDX_K = 1, 2048
         IF (A_ILD(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ILD', IDX_K, A_ILD(IDX_K)
         END IF
  108 CONTINUE
      DO 109 IDX_K = 1, 2048
         IF (A_IW(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IW', IDX_K, A_IW(IDX_K)
         END IF
  109 CONTINUE
      DO 110 IDX_K = 1, 2048
         IF (CMN_BANDD(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDD', IDX_K, CMN_BANDD(IDX_K)
         END IF
  110 CONTINUE
      DO 111 IDX_K = 1, 2048
         IF (CMN_BANDS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDS', IDX_K, CMN_BANDS(IDX_K)
         END IF
  111 CONTINUE
C     ---- CASE 2 ----
      DO 112 IDX_K = 1, 2048
         CMN_BANDD(IDX_K) = 0
  112 CONTINUE
      CMN_BANDD(1) = 1
      CMN_BANDD(2) = 2
      CMN_BANDD(3) = 3
      CMN_BANDD(4) = 4
      CMN_BANDD(5) = 1
      CMN_BANDD(6) = 2
      CMN_BANDD(7) = 3
      CMN_BANDD(8) = 4
      CMN_BANDD(9) = 1
      CMN_BANDD(10) = 2
      CMN_BANDD(11) = 3
      CMN_BANDD(12) = 4
      CMN_BANDD(13) = 1
      CMN_BANDD(14) = 2
      CMN_BANDD(15) = 3
      CMN_BANDD(16) = 4
      DO 113 IDX_K = 1, 2048
         CMN_BANDS(IDX_K) = 0
  113 CONTINUE
      CMN_BANDS(1) = 1
      CMN_BANDS(2) = 2
      CMN_BANDS(3) = 3
      CMN_BANDS(4) = 4
      CMN_BANDS(5) = 1
      CMN_BANDS(6) = 2
      CMN_BANDS(7) = 3
      CMN_BANDS(8) = 4
      CMN_BANDS(9) = 1
      CMN_BANDS(10) = 2
      CMN_BANDS(11) = 3
      CMN_BANDS(12) = 4
      CMN_BANDS(13) = 1
      CMN_BANDS(14) = 2
      CMN_BANDS(15) = 3
      CMN_BANDS(16) = 4
      DO 114 IDX_K = 1, 2048
         A_IDEG(IDX_K) = 0
  114 CONTINUE
      A_IDEG(1) = 4
      A_IDEG(2) = 1
      A_IDEG(3) = 2
      A_IDEG(4) = 3
      A_IDEG(5) = 4
      A_IDEG(6) = 1
      A_IDEG(7) = 2
      A_IDEG(8) = 3
      A_IDEG(9) = 4
      A_IDEG(10) = 1
      A_IDEG(11) = 2
      A_IDEG(12) = 3
      A_IDEG(13) = 4
      A_IDEG(14) = 1
      A_IDEG(15) = 2
      A_IDEG(16) = 3
      A_IDEG(17) = 4
      A_IDEG(18) = 1
      A_IDEG(19) = 2
      A_IDEG(20) = 3
      A_IDEG(21) = 4
      A_IDEG(22) = 1
      A_IDEG(23) = 2
      A_IDEG(24) = 3
      A_IDEG(25) = 4
      A_IDEG(26) = 1
      A_IDEG(27) = 2
      A_IDEG(28) = 3
      A_IDEG(29) = 4
      A_IDEG(30) = 1
      A_IDEG(31) = 2
      A_IDEG(32) = 3
      DO 115 IDX_K = 1, 2048
         A_NEW(IDX_K) = 0
  115 CONTINUE
      A_NEW(1) = 4
      A_NEW(2) = 1
      A_NEW(3) = 2
      A_NEW(4) = 3
      A_NEW(5) = 4
      A_NEW(6) = 1
      A_NEW(7) = 2
      A_NEW(8) = 3
      A_NEW(9) = 4
      A_NEW(10) = 1
      A_NEW(11) = 2
      A_NEW(12) = 3
      A_NEW(13) = 4
      A_NEW(14) = 1
      A_NEW(15) = 2
      A_NEW(16) = 3
      A_NEW(17) = 4
      A_NEW(18) = 1
      A_NEW(19) = 2
      A_NEW(20) = 3
      A_NEW(21) = 4
      A_NEW(22) = 1
      A_NEW(23) = 2
      A_NEW(24) = 3
      A_NEW(25) = 4
      A_NEW(26) = 1
      A_NEW(27) = 2
      A_NEW(28) = 3
      A_NEW(29) = 4
      A_NEW(30) = 1
      A_NEW(31) = 2
      A_NEW(32) = 3
      DO 116 IDX_K = 1, 2048
         A_ILD(IDX_K) = 0
  116 CONTINUE
      A_ILD(1) = 4
      A_ILD(2) = 1
      A_ILD(3) = 2
      A_ILD(4) = 3
      A_ILD(5) = 4
      A_ILD(6) = 1
      A_ILD(7) = 2
      A_ILD(8) = 3
      A_ILD(9) = 4
      A_ILD(10) = 1
      A_ILD(11) = 2
      A_ILD(12) = 3
      A_ILD(13) = 4
      A_ILD(14) = 1
      A_ILD(15) = 2
      A_ILD(16) = 3
      A_ILD(17) = 4
      A_ILD(18) = 1
      A_ILD(19) = 2
      A_ILD(20) = 3
      A_ILD(21) = 4
      A_ILD(22) = 1
      A_ILD(23) = 2
      A_ILD(24) = 3
      A_ILD(25) = 4
      A_ILD(26) = 1
      A_ILD(27) = 2
      A_ILD(28) = 3
      A_ILD(29) = 4
      A_ILD(30) = 1
      A_ILD(31) = 2
      A_ILD(32) = 3
      DO 117 IDX_K = 1, 2048
         A_IW(IDX_K) = 0
  117 CONTINUE
      A_IW(1) = 4
      A_IW(2) = 1
      A_IW(3) = 2
      A_IW(4) = 3
      A_IW(5) = 4
      A_IW(6) = 1
      A_IW(7) = 2
      A_IW(8) = 3
      A_IW(9) = 4
      A_IW(10) = 1
      A_IW(11) = 2
      A_IW(12) = 3
      A_IW(13) = 4
      A_IW(14) = 1
      A_IW(15) = 2
      A_IW(16) = 3
      A_IW(17) = 4
      A_IW(18) = 1
      A_IW(19) = 2
      A_IW(20) = 3
      A_IW(21) = 4
      A_IW(22) = 1
      A_IW(23) = 2
      A_IW(24) = 3
      A_IW(25) = 4
      A_IW(26) = 1
      A_IW(27) = 2
      A_IW(28) = 3
      A_IW(29) = 4
      A_IW(30) = 1
      A_IW(31) = 2
      A_IW(32) = 3
      CALL STACK(A_IDEG, A_NEW, A_ILD, A_IW)
      WRITE (6, 900) 2
      DO 118 IDX_K = 1, 2048
         IF (A_NEW(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NEW', IDX_K, A_NEW(IDX_K)
         END IF
  118 CONTINUE
      DO 119 IDX_K = 1, 2048
         IF (A_ILD(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ILD', IDX_K, A_ILD(IDX_K)
         END IF
  119 CONTINUE
      DO 120 IDX_K = 1, 2048
         IF (A_IW(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IW', IDX_K, A_IW(IDX_K)
         END IF
  120 CONTINUE
      DO 121 IDX_K = 1, 2048
         IF (CMN_BANDD(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDD', IDX_K, CMN_BANDD(IDX_K)
         END IF
  121 CONTINUE
      DO 122 IDX_K = 1, 2048
         IF (CMN_BANDS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDS', IDX_K, CMN_BANDS(IDX_K)
         END IF
  122 CONTINUE
C     ---- CASE 3 ----
      DO 123 IDX_K = 1, 2048
         CMN_BANDD(IDX_K) = 0
  123 CONTINUE
      CMN_BANDD(1) = 4
      CMN_BANDD(2) = 1
      CMN_BANDD(3) = 2
      CMN_BANDD(4) = 3
      CMN_BANDD(5) = 4
      CMN_BANDD(6) = 1
      CMN_BANDD(7) = 2
      CMN_BANDD(8) = 3
      CMN_BANDD(9) = 4
      CMN_BANDD(10) = 1
      CMN_BANDD(11) = 2
      CMN_BANDD(12) = 3
      CMN_BANDD(13) = 4
      CMN_BANDD(14) = 1
      CMN_BANDD(15) = 2
      CMN_BANDD(16) = 3
      DO 124 IDX_K = 1, 2048
         CMN_BANDS(IDX_K) = 0
  124 CONTINUE
      CMN_BANDS(1) = 4
      CMN_BANDS(2) = 1
      CMN_BANDS(3) = 2
      CMN_BANDS(4) = 3
      CMN_BANDS(5) = 4
      CMN_BANDS(6) = 1
      CMN_BANDS(7) = 2
      CMN_BANDS(8) = 3
      CMN_BANDS(9) = 4
      CMN_BANDS(10) = 1
      CMN_BANDS(11) = 2
      CMN_BANDS(12) = 3
      CMN_BANDS(13) = 4
      CMN_BANDS(14) = 1
      CMN_BANDS(15) = 2
      CMN_BANDS(16) = 3
      DO 125 IDX_K = 1, 2048
         A_IDEG(IDX_K) = 0
  125 CONTINUE
      A_IDEG(1) = 3
      A_IDEG(2) = 4
      A_IDEG(3) = 1
      A_IDEG(4) = 2
      A_IDEG(5) = 3
      A_IDEG(6) = 4
      A_IDEG(7) = 1
      A_IDEG(8) = 2
      A_IDEG(9) = 3
      A_IDEG(10) = 4
      A_IDEG(11) = 1
      A_IDEG(12) = 2
      A_IDEG(13) = 3
      A_IDEG(14) = 4
      A_IDEG(15) = 1
      A_IDEG(16) = 2
      A_IDEG(17) = 3
      A_IDEG(18) = 4
      A_IDEG(19) = 1
      A_IDEG(20) = 2
      A_IDEG(21) = 3
      A_IDEG(22) = 4
      A_IDEG(23) = 1
      A_IDEG(24) = 2
      A_IDEG(25) = 3
      A_IDEG(26) = 4
      A_IDEG(27) = 1
      A_IDEG(28) = 2
      A_IDEG(29) = 3
      A_IDEG(30) = 4
      A_IDEG(31) = 1
      A_IDEG(32) = 2
      DO 126 IDX_K = 1, 2048
         A_NEW(IDX_K) = 0
  126 CONTINUE
      A_NEW(1) = 3
      A_NEW(2) = 4
      A_NEW(3) = 1
      A_NEW(4) = 2
      A_NEW(5) = 3
      A_NEW(6) = 4
      A_NEW(7) = 1
      A_NEW(8) = 2
      A_NEW(9) = 3
      A_NEW(10) = 4
      A_NEW(11) = 1
      A_NEW(12) = 2
      A_NEW(13) = 3
      A_NEW(14) = 4
      A_NEW(15) = 1
      A_NEW(16) = 2
      A_NEW(17) = 3
      A_NEW(18) = 4
      A_NEW(19) = 1
      A_NEW(20) = 2
      A_NEW(21) = 3
      A_NEW(22) = 4
      A_NEW(23) = 1
      A_NEW(24) = 2
      A_NEW(25) = 3
      A_NEW(26) = 4
      A_NEW(27) = 1
      A_NEW(28) = 2
      A_NEW(29) = 3
      A_NEW(30) = 4
      A_NEW(31) = 1
      A_NEW(32) = 2
      DO 127 IDX_K = 1, 2048
         A_ILD(IDX_K) = 0
  127 CONTINUE
      A_ILD(1) = 3
      A_ILD(2) = 4
      A_ILD(3) = 1
      A_ILD(4) = 2
      A_ILD(5) = 3
      A_ILD(6) = 4
      A_ILD(7) = 1
      A_ILD(8) = 2
      A_ILD(9) = 3
      A_ILD(10) = 4
      A_ILD(11) = 1
      A_ILD(12) = 2
      A_ILD(13) = 3
      A_ILD(14) = 4
      A_ILD(15) = 1
      A_ILD(16) = 2
      A_ILD(17) = 3
      A_ILD(18) = 4
      A_ILD(19) = 1
      A_ILD(20) = 2
      A_ILD(21) = 3
      A_ILD(22) = 4
      A_ILD(23) = 1
      A_ILD(24) = 2
      A_ILD(25) = 3
      A_ILD(26) = 4
      A_ILD(27) = 1
      A_ILD(28) = 2
      A_ILD(29) = 3
      A_ILD(30) = 4
      A_ILD(31) = 1
      A_ILD(32) = 2
      DO 128 IDX_K = 1, 2048
         A_IW(IDX_K) = 0
  128 CONTINUE
      A_IW(1) = 3
      A_IW(2) = 4
      A_IW(3) = 1
      A_IW(4) = 2
      A_IW(5) = 3
      A_IW(6) = 4
      A_IW(7) = 1
      A_IW(8) = 2
      A_IW(9) = 3
      A_IW(10) = 4
      A_IW(11) = 1
      A_IW(12) = 2
      A_IW(13) = 3
      A_IW(14) = 4
      A_IW(15) = 1
      A_IW(16) = 2
      A_IW(17) = 3
      A_IW(18) = 4
      A_IW(19) = 1
      A_IW(20) = 2
      A_IW(21) = 3
      A_IW(22) = 4
      A_IW(23) = 1
      A_IW(24) = 2
      A_IW(25) = 3
      A_IW(26) = 4
      A_IW(27) = 1
      A_IW(28) = 2
      A_IW(29) = 3
      A_IW(30) = 4
      A_IW(31) = 1
      A_IW(32) = 2
      CALL STACK(A_IDEG, A_NEW, A_ILD, A_IW)
      WRITE (6, 900) 3
      DO 129 IDX_K = 1, 2048
         IF (A_NEW(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'NEW', IDX_K, A_NEW(IDX_K)
         END IF
  129 CONTINUE
      DO 130 IDX_K = 1, 2048
         IF (A_ILD(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ILD', IDX_K, A_ILD(IDX_K)
         END IF
  130 CONTINUE
      DO 131 IDX_K = 1, 2048
         IF (A_IW(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'IW', IDX_K, A_IW(IDX_K)
         END IF
  131 CONTINUE
      DO 132 IDX_K = 1, 2048
         IF (CMN_BANDD(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDD', IDX_K, CMN_BANDD(IDX_K)
         END IF
  132 CONTINUE
      DO 133 IDX_K = 1, 2048
         IF (CMN_BANDS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDS', IDX_K, CMN_BANDS(IDX_K)
         END IF
  133 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
