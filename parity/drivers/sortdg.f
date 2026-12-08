      PROGRAM SORTDR
C     Auto-generated bit-exact parity driver for SORTDG (Rusty Etch).
      INTEGER CMN_BANDG(2048)
      COMMON /BANDG/ CMN_BANDG
      INTEGER A_STK1(2048)
      INTEGER A_STK2(2048)
      INTEGER A_X1
      INTEGER A_X2
      INTEGER A_NDEG(2048)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_BANDG(IDX_K) = 0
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
         A_STK1(IDX_K) = 0
  102 CONTINUE
      A_STK1(1) = 1
      A_STK1(2) = 2
      A_STK1(3) = 3
      A_STK1(4) = 4
      A_STK1(5) = 1
      A_STK1(6) = 2
      A_STK1(7) = 3
      A_STK1(8) = 4
      A_STK1(9) = 1
      A_STK1(10) = 2
      A_STK1(11) = 3
      A_STK1(12) = 4
      A_STK1(13) = 1
      A_STK1(14) = 2
      A_STK1(15) = 3
      A_STK1(16) = 4
      A_STK1(17) = 1
      A_STK1(18) = 2
      A_STK1(19) = 3
      A_STK1(20) = 4
      A_STK1(21) = 1
      A_STK1(22) = 2
      A_STK1(23) = 3
      A_STK1(24) = 4
      A_STK1(25) = 1
      A_STK1(26) = 2
      A_STK1(27) = 3
      A_STK1(28) = 4
      A_STK1(29) = 1
      A_STK1(30) = 2
      A_STK1(31) = 3
      A_STK1(32) = 4
      DO 103 IDX_K = 1, 2048
         A_STK2(IDX_K) = 0
  103 CONTINUE
      A_STK2(1) = 1
      A_STK2(2) = 2
      A_STK2(3) = 3
      A_STK2(4) = 4
      A_STK2(5) = 1
      A_STK2(6) = 2
      A_STK2(7) = 3
      A_STK2(8) = 4
      A_STK2(9) = 1
      A_STK2(10) = 2
      A_STK2(11) = 3
      A_STK2(12) = 4
      A_STK2(13) = 1
      A_STK2(14) = 2
      A_STK2(15) = 3
      A_STK2(16) = 4
      A_STK2(17) = 1
      A_STK2(18) = 2
      A_STK2(19) = 3
      A_STK2(20) = 4
      A_STK2(21) = 1
      A_STK2(22) = 2
      A_STK2(23) = 3
      A_STK2(24) = 4
      A_STK2(25) = 1
      A_STK2(26) = 2
      A_STK2(27) = 3
      A_STK2(28) = 4
      A_STK2(29) = 1
      A_STK2(30) = 2
      A_STK2(31) = 3
      A_STK2(32) = 4
      A_X1 = 1
      A_X2 = 2
      DO 104 IDX_K = 1, 2048
         A_NDEG(IDX_K) = 0
  104 CONTINUE
      A_NDEG(1) = 1
      A_NDEG(2) = 2
      A_NDEG(3) = 3
      A_NDEG(4) = 4
      A_NDEG(5) = 1
      A_NDEG(6) = 2
      A_NDEG(7) = 3
      A_NDEG(8) = 4
      A_NDEG(9) = 1
      A_NDEG(10) = 2
      A_NDEG(11) = 3
      A_NDEG(12) = 4
      A_NDEG(13) = 1
      A_NDEG(14) = 2
      A_NDEG(15) = 3
      A_NDEG(16) = 4
      A_NDEG(17) = 1
      A_NDEG(18) = 2
      A_NDEG(19) = 3
      A_NDEG(20) = 4
      A_NDEG(21) = 1
      A_NDEG(22) = 2
      A_NDEG(23) = 3
      A_NDEG(24) = 4
      A_NDEG(25) = 1
      A_NDEG(26) = 2
      A_NDEG(27) = 3
      A_NDEG(28) = 4
      A_NDEG(29) = 1
      A_NDEG(30) = 2
      A_NDEG(31) = 3
      A_NDEG(32) = 4
      CALL SORTDG(A_STK1, A_STK2, A_X1, A_X2, A_NDEG)
      WRITE (6, 900) 1
      DO 105 IDX_K = 1, 2048
         IF (A_STK1(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STK1', IDX_K, A_STK1(IDX_K)
         END IF
  105 CONTINUE
      DO 106 IDX_K = 1, 2048
         IF (A_STK2(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STK2', IDX_K, A_STK2(IDX_K)
         END IF
  106 CONTINUE
      WRITE (6, 908) 'X1', 1, A_X1
      DO 107 IDX_K = 1, 2048
         IF (CMN_BANDG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDG', IDX_K, CMN_BANDG(IDX_K)
         END IF
  107 CONTINUE
C     ---- CASE 2 ----
      DO 108 IDX_K = 1, 2048
         CMN_BANDG(IDX_K) = 0
  108 CONTINUE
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
      DO 109 IDX_K = 1, 2048
         A_STK1(IDX_K) = 0
  109 CONTINUE
      A_STK1(1) = 4
      A_STK1(2) = 1
      A_STK1(3) = 2
      A_STK1(4) = 3
      A_STK1(5) = 4
      A_STK1(6) = 1
      A_STK1(7) = 2
      A_STK1(8) = 3
      A_STK1(9) = 4
      A_STK1(10) = 1
      A_STK1(11) = 2
      A_STK1(12) = 3
      A_STK1(13) = 4
      A_STK1(14) = 1
      A_STK1(15) = 2
      A_STK1(16) = 3
      A_STK1(17) = 4
      A_STK1(18) = 1
      A_STK1(19) = 2
      A_STK1(20) = 3
      A_STK1(21) = 4
      A_STK1(22) = 1
      A_STK1(23) = 2
      A_STK1(24) = 3
      A_STK1(25) = 4
      A_STK1(26) = 1
      A_STK1(27) = 2
      A_STK1(28) = 3
      A_STK1(29) = 4
      A_STK1(30) = 1
      A_STK1(31) = 2
      A_STK1(32) = 3
      DO 110 IDX_K = 1, 2048
         A_STK2(IDX_K) = 0
  110 CONTINUE
      A_STK2(1) = 4
      A_STK2(2) = 1
      A_STK2(3) = 2
      A_STK2(4) = 3
      A_STK2(5) = 4
      A_STK2(6) = 1
      A_STK2(7) = 2
      A_STK2(8) = 3
      A_STK2(9) = 4
      A_STK2(10) = 1
      A_STK2(11) = 2
      A_STK2(12) = 3
      A_STK2(13) = 4
      A_STK2(14) = 1
      A_STK2(15) = 2
      A_STK2(16) = 3
      A_STK2(17) = 4
      A_STK2(18) = 1
      A_STK2(19) = 2
      A_STK2(20) = 3
      A_STK2(21) = 4
      A_STK2(22) = 1
      A_STK2(23) = 2
      A_STK2(24) = 3
      A_STK2(25) = 4
      A_STK2(26) = 1
      A_STK2(27) = 2
      A_STK2(28) = 3
      A_STK2(29) = 4
      A_STK2(30) = 1
      A_STK2(31) = 2
      A_STK2(32) = 3
      A_X1 = 1
      A_X2 = 1
      DO 111 IDX_K = 1, 2048
         A_NDEG(IDX_K) = 0
  111 CONTINUE
      A_NDEG(1) = 4
      A_NDEG(2) = 1
      A_NDEG(3) = 2
      A_NDEG(4) = 3
      A_NDEG(5) = 4
      A_NDEG(6) = 1
      A_NDEG(7) = 2
      A_NDEG(8) = 3
      A_NDEG(9) = 4
      A_NDEG(10) = 1
      A_NDEG(11) = 2
      A_NDEG(12) = 3
      A_NDEG(13) = 4
      A_NDEG(14) = 1
      A_NDEG(15) = 2
      A_NDEG(16) = 3
      A_NDEG(17) = 4
      A_NDEG(18) = 1
      A_NDEG(19) = 2
      A_NDEG(20) = 3
      A_NDEG(21) = 4
      A_NDEG(22) = 1
      A_NDEG(23) = 2
      A_NDEG(24) = 3
      A_NDEG(25) = 4
      A_NDEG(26) = 1
      A_NDEG(27) = 2
      A_NDEG(28) = 3
      A_NDEG(29) = 4
      A_NDEG(30) = 1
      A_NDEG(31) = 2
      A_NDEG(32) = 3
      CALL SORTDG(A_STK1, A_STK2, A_X1, A_X2, A_NDEG)
      WRITE (6, 900) 2
      DO 112 IDX_K = 1, 2048
         IF (A_STK1(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STK1', IDX_K, A_STK1(IDX_K)
         END IF
  112 CONTINUE
      DO 113 IDX_K = 1, 2048
         IF (A_STK2(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STK2', IDX_K, A_STK2(IDX_K)
         END IF
  113 CONTINUE
      WRITE (6, 908) 'X1', 1, A_X1
      DO 114 IDX_K = 1, 2048
         IF (CMN_BANDG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDG', IDX_K, CMN_BANDG(IDX_K)
         END IF
  114 CONTINUE
C     ---- CASE 3 ----
      DO 115 IDX_K = 1, 2048
         CMN_BANDG(IDX_K) = 0
  115 CONTINUE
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
      DO 116 IDX_K = 1, 2048
         A_STK1(IDX_K) = 0
  116 CONTINUE
      A_STK1(1) = 3
      A_STK1(2) = 4
      A_STK1(3) = 1
      A_STK1(4) = 2
      A_STK1(5) = 3
      A_STK1(6) = 4
      A_STK1(7) = 1
      A_STK1(8) = 2
      A_STK1(9) = 3
      A_STK1(10) = 4
      A_STK1(11) = 1
      A_STK1(12) = 2
      A_STK1(13) = 3
      A_STK1(14) = 4
      A_STK1(15) = 1
      A_STK1(16) = 2
      A_STK1(17) = 3
      A_STK1(18) = 4
      A_STK1(19) = 1
      A_STK1(20) = 2
      A_STK1(21) = 3
      A_STK1(22) = 4
      A_STK1(23) = 1
      A_STK1(24) = 2
      A_STK1(25) = 3
      A_STK1(26) = 4
      A_STK1(27) = 1
      A_STK1(28) = 2
      A_STK1(29) = 3
      A_STK1(30) = 4
      A_STK1(31) = 1
      A_STK1(32) = 2
      DO 117 IDX_K = 1, 2048
         A_STK2(IDX_K) = 0
  117 CONTINUE
      A_STK2(1) = 3
      A_STK2(2) = 4
      A_STK2(3) = 1
      A_STK2(4) = 2
      A_STK2(5) = 3
      A_STK2(6) = 4
      A_STK2(7) = 1
      A_STK2(8) = 2
      A_STK2(9) = 3
      A_STK2(10) = 4
      A_STK2(11) = 1
      A_STK2(12) = 2
      A_STK2(13) = 3
      A_STK2(14) = 4
      A_STK2(15) = 1
      A_STK2(16) = 2
      A_STK2(17) = 3
      A_STK2(18) = 4
      A_STK2(19) = 1
      A_STK2(20) = 2
      A_STK2(21) = 3
      A_STK2(22) = 4
      A_STK2(23) = 1
      A_STK2(24) = 2
      A_STK2(25) = 3
      A_STK2(26) = 4
      A_STK2(27) = 1
      A_STK2(28) = 2
      A_STK2(29) = 3
      A_STK2(30) = 4
      A_STK2(31) = 1
      A_STK2(32) = 2
      A_X1 = 1
      A_X2 = 3
      DO 118 IDX_K = 1, 2048
         A_NDEG(IDX_K) = 0
  118 CONTINUE
      A_NDEG(1) = 3
      A_NDEG(2) = 4
      A_NDEG(3) = 1
      A_NDEG(4) = 2
      A_NDEG(5) = 3
      A_NDEG(6) = 4
      A_NDEG(7) = 1
      A_NDEG(8) = 2
      A_NDEG(9) = 3
      A_NDEG(10) = 4
      A_NDEG(11) = 1
      A_NDEG(12) = 2
      A_NDEG(13) = 3
      A_NDEG(14) = 4
      A_NDEG(15) = 1
      A_NDEG(16) = 2
      A_NDEG(17) = 3
      A_NDEG(18) = 4
      A_NDEG(19) = 1
      A_NDEG(20) = 2
      A_NDEG(21) = 3
      A_NDEG(22) = 4
      A_NDEG(23) = 1
      A_NDEG(24) = 2
      A_NDEG(25) = 3
      A_NDEG(26) = 4
      A_NDEG(27) = 1
      A_NDEG(28) = 2
      A_NDEG(29) = 3
      A_NDEG(30) = 4
      A_NDEG(31) = 1
      A_NDEG(32) = 2
      CALL SORTDG(A_STK1, A_STK2, A_X1, A_X2, A_NDEG)
      WRITE (6, 900) 3
      DO 119 IDX_K = 1, 2048
         IF (A_STK1(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STK1', IDX_K, A_STK1(IDX_K)
         END IF
  119 CONTINUE
      DO 120 IDX_K = 1, 2048
         IF (A_STK2(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'STK2', IDX_K, A_STK2(IDX_K)
         END IF
  120 CONTINUE
      WRITE (6, 908) 'X1', 1, A_X1
      DO 121 IDX_K = 1, 2048
         IF (CMN_BANDG(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BANDG', IDX_K, CMN_BANDG(IDX_K)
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
