      PROGRAM ALG9DR
C     Auto-generated bit-exact parity driver for ALG9 (Rusty Etch).
      INTEGER CMN_GAS(2048)
      COMMON /GAS/ CMN_GAS
      REAL A_H
      REAL A_S
      REAL A_V2
      REAL ALG9, RES_VAL
      EXTERNAL ALG9
      INTEGER IDX_K
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_GAS(IDX_K) = 0
  101 CONTINUE
      CMN_GAS(1) = 1
      CMN_GAS(2) = 2
      CMN_GAS(3) = 3
      CMN_GAS(4) = 4
      CMN_GAS(5) = 5
      CMN_GAS(6) = 6
      CMN_GAS(7) = 0
      CMN_GAS(8) = 1
      CMN_GAS(9) = 2
      CMN_GAS(10) = 3
      CMN_GAS(11) = 4
      CMN_GAS(12) = 5
      CMN_GAS(13) = 6
      CMN_GAS(14) = 0
      CMN_GAS(15) = 1
      CMN_GAS(16) = 2
      A_H = -3.500000E0
      A_S = -2.000000E0
      A_V2 = -0.750000E0
      RES_VAL = ALG9(A_H, A_S, A_V2)
      WRITE (6, 900) 1
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 102 IDX_K = 1, 2048
         IF (CMN_GAS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'GAS', IDX_K, CMN_GAS(IDX_K)
         END IF
  102 CONTINUE
C     ---- CASE 2 ----
      DO 103 IDX_K = 1, 2048
         CMN_GAS(IDX_K) = 0
  103 CONTINUE
      CMN_GAS(1) = 4
      CMN_GAS(2) = 5
      CMN_GAS(3) = 6
      CMN_GAS(4) = 0
      CMN_GAS(5) = 1
      CMN_GAS(6) = 2
      CMN_GAS(7) = 3
      CMN_GAS(8) = 4
      CMN_GAS(9) = 5
      CMN_GAS(10) = 6
      CMN_GAS(11) = 0
      CMN_GAS(12) = 1
      CMN_GAS(13) = 2
      CMN_GAS(14) = 3
      CMN_GAS(15) = 4
      CMN_GAS(16) = 5
      A_H = 0.000000E0
      A_S = 0.000000E0
      A_V2 = 0.000000E0
      RES_VAL = ALG9(A_H, A_S, A_V2)
      WRITE (6, 900) 2
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 104 IDX_K = 1, 2048
         IF (CMN_GAS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'GAS', IDX_K, CMN_GAS(IDX_K)
         END IF
  104 CONTINUE
C     ---- CASE 3 ----
      DO 105 IDX_K = 1, 2048
         CMN_GAS(IDX_K) = 0
  105 CONTINUE
      CMN_GAS(1) = 0
      CMN_GAS(2) = 1
      CMN_GAS(3) = 2
      CMN_GAS(4) = 3
      CMN_GAS(5) = 4
      CMN_GAS(6) = 5
      CMN_GAS(7) = 6
      CMN_GAS(8) = 0
      CMN_GAS(9) = 1
      CMN_GAS(10) = 2
      CMN_GAS(11) = 3
      CMN_GAS(12) = 4
      CMN_GAS(13) = 5
      CMN_GAS(14) = 6
      CMN_GAS(15) = 0
      CMN_GAS(16) = 1
      A_H = 0.750000E0
      A_S = 1.750000E0
      A_V2 = 1.250000E0
      RES_VAL = ALG9(A_H, A_S, A_V2)
      WRITE (6, 900) 3
      WRITE (6, 908) 'RET', 1, RES_VAL
      DO 106 IDX_K = 1, 2048
         IF (CMN_GAS(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'GAS', IDX_K, CMN_GAS(IDX_K)
         END IF
  106 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
