      PROGRAM DISTDR
C     Auto-generated bit-exact parity driver for DIST (Rusty Etch).
      INTEGER CMN_BANDS(2048)
      COMMON /BANDS/ CMN_BANDS
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
      INTEGER A_IDEG(2048)
      INTEGER A_HIST(2048)
      INTEGER A_MEDIAN
      INTEGER A_MODD
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_BANDS(IDX_K) = 0
  101 CONTINUE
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
      DO 102 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  102 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 30030011
      CMN_SYSTEM(47) = 40060022
      CMN_SYSTEM(48) = 50090030
      CMN_SYSTEM(49) = 20120041
      CMN_SYSTEM(50) = 30150002
      CMN_SYSTEM(51) = 40180010
      CMN_SYSTEM(52) = 50210021
      CMN_SYSTEM(53) = 20240032
      CMN_SYSTEM(54) = 30270040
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
         A_HIST(IDX_K) = 0
  104 CONTINUE
      A_HIST(1) = 1
      A_HIST(2) = 2
      A_HIST(3) = 3
      A_HIST(4) = 4
      A_HIST(5) = 1
      A_HIST(6) = 2
      A_HIST(7) = 3
      A_HIST(8) = 4
      A_HIST(9) = 1
      A_HIST(10) = 2
      A_HIST(11) = 3
      A_HIST(12) = 4
      A_HIST(13) = 1
      A_HIST(14) = 2
      A_HIST(15) = 3
      A_HIST(16) = 4
      A_HIST(17) = 1
      A_HIST(18) = 2
      A_HIST(19) = 3
      A_HIST(20) = 4
      A_HIST(21) = 1
      A_HIST(22) = 2
      A_HIST(23) = 3
      A_HIST(24) = 4
      A_HIST(25) = 1
      A_HIST(26) = 2
      A_HIST(27) = 3
      A_HIST(28) = 4
      A_HIST(29) = 1
      A_HIST(30) = 2
      A_HIST(31) = 3
      A_HIST(32) = 4
      A_MEDIAN = 4
      A_MODD = 2
      CALL DIST(A_IDEG, A_HIST, A_MEDIAN, A_MODD)
      WRITE (6, 900) 1
      DO 105 IDX_K = 1, 2048
         IF (A_HIST(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'HIST', IDX_K, A_HIST(IDX_K)
         END IF
  105 CONTINUE
      WRITE (6, 908) 'MEDIAN', 1, A_MEDIAN
      WRITE (6, 908) 'MODD', 1, A_MODD
      DO 106 IDX_K = 1, 2048
         IF (CMN_BANDS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDS', IDX_K, CMN_BANDS(IDX_K)
         END IF
  106 CONTINUE
      DO 107 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  107 CONTINUE
C     ---- CASE 2 ----
      DO 108 IDX_K = 1, 2048
         CMN_BANDS(IDX_K) = 0
  108 CONTINUE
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
      DO 109 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  109 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 40030021
      CMN_SYSTEM(47) = 50060032
      CMN_SYSTEM(48) = 20090040
      CMN_SYSTEM(49) = 30120001
      CMN_SYSTEM(50) = 40150012
      CMN_SYSTEM(51) = 50180020
      CMN_SYSTEM(52) = 20210031
      CMN_SYSTEM(53) = 30240042
      CMN_SYSTEM(54) = 40270000
      DO 110 IDX_K = 1, 2048
         A_IDEG(IDX_K) = 0
  110 CONTINUE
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
      DO 111 IDX_K = 1, 2048
         A_HIST(IDX_K) = 0
  111 CONTINUE
      A_HIST(1) = 4
      A_HIST(2) = 1
      A_HIST(3) = 2
      A_HIST(4) = 3
      A_HIST(5) = 4
      A_HIST(6) = 1
      A_HIST(7) = 2
      A_HIST(8) = 3
      A_HIST(9) = 4
      A_HIST(10) = 1
      A_HIST(11) = 2
      A_HIST(12) = 3
      A_HIST(13) = 4
      A_HIST(14) = 1
      A_HIST(15) = 2
      A_HIST(16) = 3
      A_HIST(17) = 4
      A_HIST(18) = 1
      A_HIST(19) = 2
      A_HIST(20) = 3
      A_HIST(21) = 4
      A_HIST(22) = 1
      A_HIST(23) = 2
      A_HIST(24) = 3
      A_HIST(25) = 4
      A_HIST(26) = 1
      A_HIST(27) = 2
      A_HIST(28) = 3
      A_HIST(29) = 4
      A_HIST(30) = 1
      A_HIST(31) = 2
      A_HIST(32) = 3
      A_MEDIAN = 1
      A_MODD = 1
      CALL DIST(A_IDEG, A_HIST, A_MEDIAN, A_MODD)
      WRITE (6, 900) 2
      DO 112 IDX_K = 1, 2048
         IF (A_HIST(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'HIST', IDX_K, A_HIST(IDX_K)
         END IF
  112 CONTINUE
      WRITE (6, 908) 'MEDIAN', 1, A_MEDIAN
      WRITE (6, 908) 'MODD', 1, A_MODD
      DO 113 IDX_K = 1, 2048
         IF (CMN_BANDS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDS', IDX_K, CMN_BANDS(IDX_K)
         END IF
  113 CONTINUE
      DO 114 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  114 CONTINUE
C     ---- CASE 3 ----
      DO 115 IDX_K = 1, 2048
         CMN_BANDS(IDX_K) = 0
  115 CONTINUE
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
      DO 116 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  116 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 50030031
      CMN_SYSTEM(47) = 20060042
      CMN_SYSTEM(48) = 30090000
      CMN_SYSTEM(49) = 40120011
      CMN_SYSTEM(50) = 50150022
      CMN_SYSTEM(51) = 20180030
      CMN_SYSTEM(52) = 30210041
      CMN_SYSTEM(53) = 40240002
      CMN_SYSTEM(54) = 50270010
      DO 117 IDX_K = 1, 2048
         A_IDEG(IDX_K) = 0
  117 CONTINUE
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
      DO 118 IDX_K = 1, 2048
         A_HIST(IDX_K) = 0
  118 CONTINUE
      A_HIST(1) = 3
      A_HIST(2) = 4
      A_HIST(3) = 1
      A_HIST(4) = 2
      A_HIST(5) = 3
      A_HIST(6) = 4
      A_HIST(7) = 1
      A_HIST(8) = 2
      A_HIST(9) = 3
      A_HIST(10) = 4
      A_HIST(11) = 1
      A_HIST(12) = 2
      A_HIST(13) = 3
      A_HIST(14) = 4
      A_HIST(15) = 1
      A_HIST(16) = 2
      A_HIST(17) = 3
      A_HIST(18) = 4
      A_HIST(19) = 1
      A_HIST(20) = 2
      A_HIST(21) = 3
      A_HIST(22) = 4
      A_HIST(23) = 1
      A_HIST(24) = 2
      A_HIST(25) = 3
      A_HIST(26) = 4
      A_HIST(27) = 1
      A_HIST(28) = 2
      A_HIST(29) = 3
      A_HIST(30) = 4
      A_HIST(31) = 1
      A_HIST(32) = 2
      A_MEDIAN = 4
      A_MODD = 3
      CALL DIST(A_IDEG, A_HIST, A_MEDIAN, A_MODD)
      WRITE (6, 900) 3
      DO 119 IDX_K = 1, 2048
         IF (A_HIST(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'HIST', IDX_K, A_HIST(IDX_K)
         END IF
  119 CONTINUE
      WRITE (6, 908) 'MEDIAN', 1, A_MEDIAN
      WRITE (6, 908) 'MODD', 1, A_MODD
      DO 120 IDX_K = 1, 2048
         IF (CMN_BANDS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDS', IDX_K, CMN_BANDS(IDX_K)
         END IF
  120 CONTINUE
      DO 121 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  121 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
