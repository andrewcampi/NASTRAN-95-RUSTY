      PROGRAM AKAPDR
C     Auto-generated bit-exact parity driver for AKAPPA (Rusty Etch).
      INTEGER CMN_BLK1(2048)
      COMMON /BLK1/ CMN_BLK1
      REAL A_ARG
      REAL A_BKAPPA
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_BLK1(IDX_K) = 0
  101 CONTINUE
      CMN_BLK1(1) = 2
      CMN_BLK1(2) = 3
      CMN_BLK1(3) = 4
      CMN_BLK1(4) = 1
      CMN_BLK1(5) = 2
      CMN_BLK1(6) = 3
      CMN_BLK1(7) = 4
      CMN_BLK1(8) = 1
      CMN_BLK1(9) = 2
      CMN_BLK1(10) = 3
      CMN_BLK1(11) = 4
      CMN_BLK1(12) = 1
      CMN_BLK1(13) = 2
      CMN_BLK1(14) = 3
      CMN_BLK1(15) = 4
      CMN_BLK1(16) = 1
      A_ARG = 2.500000E0
      A_BKAPPA = 1.500000E0
      CALL AKAPPA(A_ARG, A_BKAPPA)
      WRITE (6, 900) 1
      WRITE (6, 908) 'BKAPPA', 1, A_BKAPPA
      DO 102 IDX_K = 1, 2048
         IF (CMN_BLK1(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BLK1', IDX_K, CMN_BLK1(IDX_K)
         END IF
  102 CONTINUE
C     ---- CASE 2 ----
      DO 103 IDX_K = 1, 2048
         CMN_BLK1(IDX_K) = 0
  103 CONTINUE
      CMN_BLK1(1) = 1
      CMN_BLK1(2) = 2
      CMN_BLK1(3) = 3
      CMN_BLK1(4) = 4
      CMN_BLK1(5) = 1
      CMN_BLK1(6) = 2
      CMN_BLK1(7) = 3
      CMN_BLK1(8) = 4
      CMN_BLK1(9) = 1
      CMN_BLK1(10) = 2
      CMN_BLK1(11) = 3
      CMN_BLK1(12) = 4
      CMN_BLK1(13) = 1
      CMN_BLK1(14) = 2
      CMN_BLK1(15) = 3
      CMN_BLK1(16) = 4
      A_ARG = -3.000000E0
      A_BKAPPA = 0.500000E0
      CALL AKAPPA(A_ARG, A_BKAPPA)
      WRITE (6, 900) 2
      WRITE (6, 908) 'BKAPPA', 1, A_BKAPPA
      DO 104 IDX_K = 1, 2048
         IF (CMN_BLK1(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BLK1', IDX_K, CMN_BLK1(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 3 ----
      DO 105 IDX_K = 1, 2048
         CMN_BLK1(IDX_K) = 0
  105 CONTINUE
      CMN_BLK1(1) = 4
      CMN_BLK1(2) = 1
      CMN_BLK1(3) = 2
      CMN_BLK1(4) = 3
      CMN_BLK1(5) = 4
      CMN_BLK1(6) = 1
      CMN_BLK1(7) = 2
      CMN_BLK1(8) = 3
      CMN_BLK1(9) = 4
      CMN_BLK1(10) = 1
      CMN_BLK1(11) = 2
      CMN_BLK1(12) = 3
      CMN_BLK1(13) = 4
      CMN_BLK1(14) = 1
      CMN_BLK1(15) = 2
      CMN_BLK1(16) = 3
      A_ARG = 2.000000E0
      A_BKAPPA = -1.000000E0
      CALL AKAPPA(A_ARG, A_BKAPPA)
      WRITE (6, 900) 3
      WRITE (6, 908) 'BKAPPA', 1, A_BKAPPA
      DO 106 IDX_K = 1, 2048
         IF (CMN_BLK1(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'BLK1', IDX_K, CMN_BLK1(IDX_K)
         END IF
  106 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
