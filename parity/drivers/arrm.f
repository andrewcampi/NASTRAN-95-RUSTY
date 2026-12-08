      PROGRAM ARRMDR
C     Auto-generated bit-exact parity driver for ARRM (Rusty Etch).
      DOUBLE PRECISION A_P(3)
      DOUBLE PRECISION A_D(3)
      INTEGER A_ND(3)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 3
         A_P(IDX_K) = 0.0D0
  101 CONTINUE
      A_P(1) = -3.500000D0
      A_P(2) = -0.250000D0
      A_P(3) = -2.750000D0
      DO 102 IDX_K = 1, 3
         A_D(IDX_K) = 0.0D0
  102 CONTINUE
      A_D(1) = 2.000000D0
      A_D(2) = 3.750000D0
      A_D(3) = -3.250000D0
      DO 103 IDX_K = 1, 3
         A_ND(IDX_K) = 0
  103 CONTINUE
      A_ND(1) = 12
      A_ND(2) = -8
      A_ND(3) = -9
      CALL ARRM(A_P, A_D, A_ND)
      WRITE (6, 900) 1
      WRITE (6, 916) 'P', 1, A_P(1)
      WRITE (6, 916) 'P', 2, A_P(2)
      WRITE (6, 916) 'P', 3, A_P(3)
      WRITE (6, 916) 'D', 1, A_D(1)
      WRITE (6, 916) 'D', 2, A_D(2)
      WRITE (6, 916) 'D', 3, A_D(3)
      WRITE (6, 908) 'ND', 1, A_ND(1)
      WRITE (6, 908) 'ND', 2, A_ND(2)
      WRITE (6, 908) 'ND', 3, A_ND(3)
C     ---- CASE 2 ----
      DO 104 IDX_K = 1, 3
         A_P(IDX_K) = 0.0D0
  104 CONTINUE
      A_P(1) = 0.000000D0
      A_P(2) = 0.000000D0
      A_P(3) = 0.000000D0
      DO 105 IDX_K = 1, 3
         A_D(IDX_K) = 0.0D0
  105 CONTINUE
      A_D(1) = 0.000000D0
      A_D(2) = 0.000000D0
      A_D(3) = 0.000000D0
      DO 106 IDX_K = 1, 3
         A_ND(IDX_K) = 0
  106 CONTINUE
      A_ND(1) = -9
      A_ND(2) = 12
      A_ND(3) = 8
      CALL ARRM(A_P, A_D, A_ND)
      WRITE (6, 900) 2
      WRITE (6, 916) 'P', 1, A_P(1)
      WRITE (6, 916) 'P', 2, A_P(2)
      WRITE (6, 916) 'P', 3, A_P(3)
      WRITE (6, 916) 'D', 1, A_D(1)
      WRITE (6, 916) 'D', 2, A_D(2)
      WRITE (6, 916) 'D', 3, A_D(3)
      WRITE (6, 908) 'ND', 1, A_ND(1)
      WRITE (6, 908) 'ND', 2, A_ND(2)
      WRITE (6, 908) 'ND', 3, A_ND(3)
C     ---- CASE 3 ----
      DO 107 IDX_K = 1, 3
         A_P(IDX_K) = 0.0D0
  107 CONTINUE
      A_P(1) = 1.750000D0
      A_P(2) = -3.000000D0
      A_P(3) = -2.000000D0
      DO 108 IDX_K = 1, 3
         A_D(IDX_K) = 0.0D0
  108 CONTINUE
      A_D(1) = 1.250000D0
      A_D(2) = 1.250000D0
      A_D(3) = -2.500000D0
      DO 109 IDX_K = 1, 3
         A_ND(IDX_K) = 0
  109 CONTINUE
      A_ND(1) = -10
      A_ND(2) = 4
      A_ND(3) = -2
      CALL ARRM(A_P, A_D, A_ND)
      WRITE (6, 900) 3
      WRITE (6, 916) 'P', 1, A_P(1)
      WRITE (6, 916) 'P', 2, A_P(2)
      WRITE (6, 916) 'P', 3, A_P(3)
      WRITE (6, 916) 'D', 1, A_D(1)
      WRITE (6, 916) 'D', 2, A_D(2)
      WRITE (6, 916) 'D', 3, A_D(3)
      WRITE (6, 908) 'ND', 1, A_ND(1)
      WRITE (6, 908) 'ND', 2, A_ND(2)
      WRITE (6, 908) 'ND', 3, A_ND(3)
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
