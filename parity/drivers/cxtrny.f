      PROGRAM CXTRDR
C     Auto-generated bit-exact parity driver for CXTRNY (Rusty Etch).
      INTEGER CMN_CINVPX(2048)
      COMMON /CINVPX/ CMN_CINVPX
      DOUBLE PRECISION A_X(2048)
      DOUBLE PRECISION A_Y(2048)
      DOUBLE PRECISION A_ALPHA(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_CINVPX(IDX_K) = 0
  101 CONTINUE
      CMN_CINVPX(1) = 2
      CMN_CINVPX(2) = 3
      CMN_CINVPX(3) = 4
      CMN_CINVPX(4) = 1
      CMN_CINVPX(5) = 2
      CMN_CINVPX(6) = 3
      CMN_CINVPX(7) = 4
      CMN_CINVPX(8) = 1
      CMN_CINVPX(9) = 2
      CMN_CINVPX(10) = 3
      CMN_CINVPX(11) = 4
      CMN_CINVPX(12) = 1
      CMN_CINVPX(13) = 2
      CMN_CINVPX(14) = 3
      CMN_CINVPX(15) = 4
      CMN_CINVPX(16) = 1
      DO 102 IDX_K = 1, 2048
         A_X(IDX_K) = 0.0D0
  102 CONTINUE
      A_X(1) = -1.750000D0
      A_X(2) = 2.250000D0
      A_X(3) = 2.500000D0
      A_X(4) = -1.750000D0
      A_X(5) = 1.250000D0
      A_X(6) = 1.750000D0
      A_X(7) = 0.250000D0
      A_X(8) = -1.250000D0
      A_X(9) = 2.250000D0
      A_X(10) = 0.250000D0
      A_X(11) = 0.500000D0
      A_X(12) = 2.000000D0
      A_X(13) = 2.000000D0
      A_X(14) = -1.250000D0
      A_X(15) = 0.750000D0
      A_X(16) = 3.250000D0
      A_X(17) = 0.500000D0
      A_X(18) = 0.250000D0
      A_X(19) = -2.000000D0
      A_X(20) = -0.750000D0
      A_X(21) = 0.750000D0
      A_X(22) = 3.000000D0
      A_X(23) = 1.750000D0
      A_X(24) = 3.750000D0
      A_X(25) = -3.250000D0
      A_X(26) = -3.500000D0
      A_X(27) = 2.000000D0
      A_X(28) = -3.500000D0
      A_X(29) = -2.750000D0
      A_X(30) = -3.000000D0
      A_X(31) = 0.250000D0
      A_X(32) = 3.000000D0
      DO 103 IDX_K = 1, 2048
         A_Y(IDX_K) = 0.0D0
  103 CONTINUE
      A_Y(1) = 0.750000D0
      A_Y(2) = 1.000000D0
      A_Y(3) = 1.250000D0
      A_Y(4) = -0.250000D0
      A_Y(5) = -0.250000D0
      A_Y(6) = -1.000000D0
      A_Y(7) = 2.750000D0
      A_Y(8) = 3.000000D0
      A_Y(9) = -1.500000D0
      A_Y(10) = 1.750000D0
      A_Y(11) = -1.750000D0
      A_Y(12) = 0.500000D0
      A_Y(13) = 1.250000D0
      A_Y(14) = 0.500000D0
      A_Y(15) = -0.500000D0
      A_Y(16) = 1.250000D0
      A_Y(17) = 2.500000D0
      A_Y(18) = 2.250000D0
      A_Y(19) = -2.250000D0
      A_Y(20) = 3.500000D0
      A_Y(21) = -2.000000D0
      A_Y(22) = 0.750000D0
      A_Y(23) = 0.500000D0
      A_Y(24) = -1.750000D0
      A_Y(25) = 3.750000D0
      A_Y(26) = 0.500000D0
      A_Y(27) = -3.000000D0
      A_Y(28) = 1.500000D0
      A_Y(29) = 2.000000D0
      A_Y(30) = -0.750000D0
      A_Y(31) = -3.750000D0
      A_Y(32) = 3.000000D0
      DO 104 IDX_K = 1, 2048
         A_ALPHA(IDX_K) = 0.0D0
  104 CONTINUE
      A_ALPHA(1) = -2.750000D0
      A_ALPHA(2) = 1.750000D0
      A_ALPHA(3) = 0.250000D0
      A_ALPHA(4) = -3.500000D0
      A_ALPHA(5) = -2.250000D0
      A_ALPHA(6) = 2.250000D0
      A_ALPHA(7) = -1.750000D0
      A_ALPHA(8) = -0.500000D0
      A_ALPHA(9) = 0.250000D0
      A_ALPHA(10) = -1.750000D0
      A_ALPHA(11) = 0.250000D0
      A_ALPHA(12) = -3.000000D0
      A_ALPHA(13) = -2.250000D0
      A_ALPHA(14) = -1.250000D0
      A_ALPHA(15) = 3.500000D0
      A_ALPHA(16) = -0.250000D0
      A_ALPHA(17) = 0.250000D0
      A_ALPHA(18) = 3.750000D0
      A_ALPHA(19) = -1.750000D0
      A_ALPHA(20) = 0.750000D0
      A_ALPHA(21) = -2.000000D0
      A_ALPHA(22) = 1.750000D0
      A_ALPHA(23) = 1.000000D0
      A_ALPHA(24) = -2.500000D0
      A_ALPHA(25) = -1.250000D0
      A_ALPHA(26) = -0.500000D0
      A_ALPHA(27) = -2.000000D0
      A_ALPHA(28) = 2.500000D0
      A_ALPHA(29) = 0.750000D0
      A_ALPHA(30) = 2.500000D0
      A_ALPHA(31) = -2.000000D0
      A_ALPHA(32) = -2.250000D0
      CALL CXTRNY(A_X, A_Y, A_ALPHA)
      WRITE (6, 900) 1
      DO 105 IDX_K = 1, 2048
         IF (A_ALPHA(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'ALPHA', IDX_K, A_ALPHA(IDX_K)
         END IF
  105 CONTINUE
      DO 106 IDX_K = 1, 2048
         IF (CMN_CINVPX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CINVPX', IDX_K, CMN_CINVPX(IDX_K)
         END IF
  106 CONTINUE
C     ---- CASE 2 ----
      DO 107 IDX_K = 1, 2048
         CMN_CINVPX(IDX_K) = 0
  107 CONTINUE
      CMN_CINVPX(1) = 1
      CMN_CINVPX(2) = 2
      CMN_CINVPX(3) = 3
      CMN_CINVPX(4) = 4
      CMN_CINVPX(5) = 1
      CMN_CINVPX(6) = 2
      CMN_CINVPX(7) = 3
      CMN_CINVPX(8) = 4
      CMN_CINVPX(9) = 1
      CMN_CINVPX(10) = 2
      CMN_CINVPX(11) = 3
      CMN_CINVPX(12) = 4
      CMN_CINVPX(13) = 1
      CMN_CINVPX(14) = 2
      CMN_CINVPX(15) = 3
      CMN_CINVPX(16) = 4
      DO 108 IDX_K = 1, 2048
         A_X(IDX_K) = 0.0D0
  108 CONTINUE
      A_X(1) = 0.000000D0
      A_X(2) = 0.000000D0
      A_X(3) = 0.000000D0
      A_X(4) = -1.250000D0
      A_X(5) = -0.750000D0
      A_X(6) = 1.000000D0
      A_X(7) = -2.500000D0
      A_X(8) = -1.750000D0
      A_X(9) = 1.750000D0
      A_X(10) = -2.000000D0
      A_X(11) = -3.000000D0
      A_X(12) = -2.750000D0
      A_X(13) = -1.250000D0
      A_X(14) = 2.250000D0
      A_X(15) = -1.500000D0
      A_X(16) = 2.750000D0
      A_X(17) = -2.750000D0
      A_X(18) = 3.000000D0
      A_X(19) = 3.750000D0
      A_X(20) = -3.750000D0
      A_X(21) = -2.000000D0
      A_X(22) = -3.250000D0
      A_X(23) = 2.750000D0
      A_X(24) = 1.500000D0
      A_X(25) = -2.000000D0
      A_X(26) = 3.250000D0
      A_X(27) = 1.500000D0
      A_X(28) = -1.500000D0
      A_X(29) = -1.500000D0
      A_X(30) = -1.750000D0
      A_X(31) = 0.500000D0
      A_X(32) = -2.500000D0
      DO 109 IDX_K = 1, 2048
         A_Y(IDX_K) = 0.0D0
  109 CONTINUE
      A_Y(1) = 0.000000D0
      A_Y(2) = 0.000000D0
      A_Y(3) = 0.000000D0
      A_Y(4) = -3.500000D0
      A_Y(5) = -0.750000D0
      A_Y(6) = 2.500000D0
      A_Y(7) = 3.250000D0
      A_Y(8) = -1.250000D0
      A_Y(9) = 1.750000D0
      A_Y(10) = -1.250000D0
      A_Y(11) = -2.250000D0
      A_Y(12) = 2.250000D0
      A_Y(13) = 3.500000D0
      A_Y(14) = -3.000000D0
      A_Y(15) = -3.250000D0
      A_Y(16) = 0.000000D0
      A_Y(17) = -2.750000D0
      A_Y(18) = -2.500000D0
      A_Y(19) = 3.250000D0
      A_Y(20) = -2.250000D0
      A_Y(21) = 2.250000D0
      A_Y(22) = -2.250000D0
      A_Y(23) = 2.000000D0
      A_Y(24) = -0.750000D0
      A_Y(25) = -3.000000D0
      A_Y(26) = 2.750000D0
      A_Y(27) = -0.500000D0
      A_Y(28) = 1.250000D0
      A_Y(29) = -3.250000D0
      A_Y(30) = -0.250000D0
      A_Y(31) = -2.500000D0
      A_Y(32) = -3.000000D0
      DO 110 IDX_K = 1, 2048
         A_ALPHA(IDX_K) = 0.0D0
  110 CONTINUE
      A_ALPHA(1) = 0.000000D0
      A_ALPHA(2) = 0.000000D0
      A_ALPHA(3) = 0.000000D0
      A_ALPHA(4) = 3.500000D0
      A_ALPHA(5) = -1.500000D0
      A_ALPHA(6) = -0.750000D0
      A_ALPHA(7) = 2.750000D0
      A_ALPHA(8) = 1.750000D0
      A_ALPHA(9) = -0.500000D0
      A_ALPHA(10) = -3.500000D0
      A_ALPHA(11) = -0.250000D0
      A_ALPHA(12) = 2.250000D0
      A_ALPHA(13) = 3.250000D0
      A_ALPHA(14) = 1.000000D0
      A_ALPHA(15) = 3.750000D0
      A_ALPHA(16) = 3.750000D0
      A_ALPHA(17) = 1.500000D0
      A_ALPHA(18) = -2.500000D0
      A_ALPHA(19) = -0.250000D0
      A_ALPHA(20) = -1.500000D0
      A_ALPHA(21) = -0.750000D0
      A_ALPHA(22) = -3.000000D0
      A_ALPHA(23) = -0.750000D0
      A_ALPHA(24) = 1.500000D0
      A_ALPHA(25) = 0.000000D0
      A_ALPHA(26) = 2.750000D0
      A_ALPHA(27) = -1.500000D0
      A_ALPHA(28) = 1.250000D0
      A_ALPHA(29) = -3.750000D0
      A_ALPHA(30) = -1.500000D0
      A_ALPHA(31) = 0.250000D0
      A_ALPHA(32) = -0.250000D0
      CALL CXTRNY(A_X, A_Y, A_ALPHA)
      WRITE (6, 900) 2
      DO 111 IDX_K = 1, 2048
         IF (A_ALPHA(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'ALPHA', IDX_K, A_ALPHA(IDX_K)
         END IF
  111 CONTINUE
      DO 112 IDX_K = 1, 2048
         IF (CMN_CINVPX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CINVPX', IDX_K, CMN_CINVPX(IDX_K)
         END IF
  112 CONTINUE
C     ---- CASE 3 ----
      DO 113 IDX_K = 1, 2048
         CMN_CINVPX(IDX_K) = 0
  113 CONTINUE
      CMN_CINVPX(1) = 4
      CMN_CINVPX(2) = 1
      CMN_CINVPX(3) = 2
      CMN_CINVPX(4) = 3
      CMN_CINVPX(5) = 4
      CMN_CINVPX(6) = 1
      CMN_CINVPX(7) = 2
      CMN_CINVPX(8) = 3
      CMN_CINVPX(9) = 4
      CMN_CINVPX(10) = 1
      CMN_CINVPX(11) = 2
      CMN_CINVPX(12) = 3
      CMN_CINVPX(13) = 4
      CMN_CINVPX(14) = 1
      CMN_CINVPX(15) = 2
      CMN_CINVPX(16) = 3
      DO 114 IDX_K = 1, 2048
         A_X(IDX_K) = 0.0D0
  114 CONTINUE
      A_X(1) = -1.250000D0
      A_X(2) = 3.250000D0
      A_X(3) = -0.250000D0
      A_X(4) = -1.750000D0
      A_X(5) = -1.250000D0
      A_X(6) = -2.000000D0
      A_X(7) = -2.000000D0
      A_X(8) = 2.000000D0
      A_X(9) = -1.500000D0
      A_X(10) = 3.000000D0
      A_X(11) = 2.750000D0
      A_X(12) = 0.250000D0
      A_X(13) = -2.250000D0
      A_X(14) = 2.250000D0
      A_X(15) = 1.000000D0
      A_X(16) = -0.750000D0
      A_X(17) = 0.500000D0
      A_X(18) = -1.250000D0
      A_X(19) = -3.250000D0
      A_X(20) = 1.000000D0
      A_X(21) = 1.000000D0
      A_X(22) = 3.750000D0
      A_X(23) = -1.750000D0
      A_X(24) = -0.250000D0
      A_X(25) = -1.750000D0
      A_X(26) = -1.500000D0
      A_X(27) = -2.250000D0
      A_X(28) = 1.250000D0
      A_X(29) = -1.250000D0
      A_X(30) = -2.750000D0
      A_X(31) = -2.250000D0
      A_X(32) = -2.250000D0
      DO 115 IDX_K = 1, 2048
         A_Y(IDX_K) = 0.0D0
  115 CONTINUE
      A_Y(1) = 0.750000D0
      A_Y(2) = 3.500000D0
      A_Y(3) = 0.750000D0
      A_Y(4) = -3.250000D0
      A_Y(5) = 1.250000D0
      A_Y(6) = 3.750000D0
      A_Y(7) = 3.000000D0
      A_Y(8) = 3.250000D0
      A_Y(9) = 3.250000D0
      A_Y(10) = 3.750000D0
      A_Y(11) = -3.500000D0
      A_Y(12) = 0.250000D0
      A_Y(13) = -2.750000D0
      A_Y(14) = 0.500000D0
      A_Y(15) = -3.500000D0
      A_Y(16) = 2.500000D0
      A_Y(17) = 3.500000D0
      A_Y(18) = -1.750000D0
      A_Y(19) = 1.000000D0
      A_Y(20) = 2.750000D0
      A_Y(21) = -1.500000D0
      A_Y(22) = 2.000000D0
      A_Y(23) = 0.500000D0
      A_Y(24) = 0.750000D0
      A_Y(25) = -2.250000D0
      A_Y(26) = 0.750000D0
      A_Y(27) = 0.500000D0
      A_Y(28) = -2.500000D0
      A_Y(29) = -3.500000D0
      A_Y(30) = -3.000000D0
      A_Y(31) = -1.000000D0
      A_Y(32) = -2.500000D0
      DO 116 IDX_K = 1, 2048
         A_ALPHA(IDX_K) = 0.0D0
  116 CONTINUE
      A_ALPHA(1) = 0.250000D0
      A_ALPHA(2) = -3.250000D0
      A_ALPHA(3) = 0.750000D0
      A_ALPHA(4) = 1.250000D0
      A_ALPHA(5) = -3.250000D0
      A_ALPHA(6) = -2.750000D0
      A_ALPHA(7) = 0.500000D0
      A_ALPHA(8) = 1.250000D0
      A_ALPHA(9) = 3.000000D0
      A_ALPHA(10) = 1.250000D0
      A_ALPHA(11) = -1.500000D0
      A_ALPHA(12) = -3.000000D0
      A_ALPHA(13) = -1.750000D0
      A_ALPHA(14) = -2.750000D0
      A_ALPHA(15) = -1.000000D0
      A_ALPHA(16) = 3.250000D0
      A_ALPHA(17) = -3.000000D0
      A_ALPHA(18) = 2.000000D0
      A_ALPHA(19) = 1.000000D0
      A_ALPHA(20) = -0.750000D0
      A_ALPHA(21) = -3.500000D0
      A_ALPHA(22) = -1.500000D0
      A_ALPHA(23) = -1.500000D0
      A_ALPHA(24) = 0.750000D0
      A_ALPHA(25) = -2.250000D0
      A_ALPHA(26) = -3.250000D0
      A_ALPHA(27) = 0.500000D0
      A_ALPHA(28) = 0.500000D0
      A_ALPHA(29) = -1.750000D0
      A_ALPHA(30) = -1.000000D0
      A_ALPHA(31) = -0.500000D0
      A_ALPHA(32) = -0.250000D0
      CALL CXTRNY(A_X, A_Y, A_ALPHA)
      WRITE (6, 900) 3
      DO 117 IDX_K = 1, 2048
         IF (A_ALPHA(IDX_K) .NE. 0.0D0) THEN
            WRITE (6, 916) 'ALPHA', IDX_K, A_ALPHA(IDX_K)
         END IF
  117 CONTINUE
      DO 118 IDX_K = 1, 2048
         IF (CMN_CINVPX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'CINVPX', IDX_K, CMN_CINVPX(IDX_K)
         END IF
  118 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
