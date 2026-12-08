      PROGRAM CDETDR
C     Auto-generated bit-exact parity driver for CDETM2 (Rusty Etch).
      DOUBLE PRECISION A_P(6)
      DOUBLE PRECISION A_D(6)
      INTEGER A_IP(6)
      DOUBLE PRECISION A_PR(3)
      DOUBLE PRECISION A_PI(3)
      DOUBLE PRECISION A_DR(3)
      DOUBLE PRECISION A_DI(3)
      INTEGER A_IPS1(3)
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 6
         A_P(IDX_K) = 1.0D0
  101 CONTINUE
      A_P(1) = 0.250000D0
      A_P(2) = 2.000000D0
      A_P(3) = -1.500000D0
      A_P(4) = 2.750000D0
      A_P(5) = 0.750000D0
      A_P(6) = 2.500000D0
      DO 102 IDX_K = 1, 6
         A_D(IDX_K) = 1.0D0
  102 CONTINUE
      A_D(1) = 3.000000D0
      A_D(2) = -0.500000D0
      A_D(3) = 1.750000D0
      A_D(4) = 0.250000D0
      A_D(5) = -3.000000D0
      A_D(6) = -1.500000D0
      DO 103 IDX_K = 1, 6
         A_IP(IDX_K) = 1
  103 CONTINUE
      A_IP(1) = 1
      A_IP(2) = 2
      A_IP(3) = 3
      A_IP(4) = 4
      A_IP(5) = 1
      A_IP(6) = 2
      DO 104 IDX_K = 1, 3
         A_PR(IDX_K) = 1.0D0
  104 CONTINUE
      A_PR(1) = 3.750000D0
      A_PR(2) = 1.500000D0
      A_PR(3) = -1.250000D0
      DO 105 IDX_K = 1, 3
         A_PI(IDX_K) = 1.0D0
  105 CONTINUE
      A_PI(1) = -3.750000D0
      A_PI(2) = -2.750000D0
      A_PI(3) = -2.000000D0
      DO 106 IDX_K = 1, 3
         A_DR(IDX_K) = 1.0D0
  106 CONTINUE
      A_DR(1) = -1.000000D0
      A_DR(2) = 0.250000D0
      A_DR(3) = 1.250000D0
      DO 107 IDX_K = 1, 3
         A_DI(IDX_K) = 1.0D0
  107 CONTINUE
      A_DI(1) = -2.250000D0
      A_DI(2) = -2.000000D0
      A_DI(3) = -1.000000D0
      DO 108 IDX_K = 1, 3
         A_IPS1(IDX_K) = 1
  108 CONTINUE
      A_IPS1(1) = 1
      A_IPS1(2) = 2
      A_IPS1(3) = 3
      CALL CDETM2(A_P, A_D, A_IP, A_PR, A_PI, A_DR, A_DI, A_IPS1)
      WRITE (6, 900) 1
      WRITE (6, 916) 'PR', 1, A_PR(1)
      WRITE (6, 916) 'PR', 2, A_PR(2)
      WRITE (6, 916) 'PR', 3, A_PR(3)
      WRITE (6, 916) 'PI', 1, A_PI(1)
      WRITE (6, 916) 'PI', 2, A_PI(2)
      WRITE (6, 916) 'PI', 3, A_PI(3)
      WRITE (6, 916) 'DR', 1, A_DR(1)
      WRITE (6, 916) 'DR', 2, A_DR(2)
      WRITE (6, 916) 'DR', 3, A_DR(3)
      WRITE (6, 916) 'DI', 1, A_DI(1)
      WRITE (6, 916) 'DI', 2, A_DI(2)
      WRITE (6, 916) 'DI', 3, A_DI(3)
      WRITE (6, 908) 'IPS1', 1, A_IPS1(1)
      WRITE (6, 908) 'IPS1', 2, A_IPS1(2)
      WRITE (6, 908) 'IPS1', 3, A_IPS1(3)
C     ---- CASE 2 ----
      DO 109 IDX_K = 1, 6
         A_P(IDX_K) = 1.0D0
  109 CONTINUE
      A_P(1) = 1.250000D0
      A_P(2) = -3.000000D0
      A_P(3) = 1.000000D0
      A_P(4) = 0.750000D0
      A_P(5) = 0.250000D0
      A_P(6) = -1.500000D0
      DO 110 IDX_K = 1, 6
         A_D(IDX_K) = 1.0D0
  110 CONTINUE
      A_D(1) = -1.000000D0
      A_D(2) = 1.250000D0
      A_D(3) = -1.750000D0
      A_D(4) = 3.000000D0
      A_D(5) = -2.750000D0
      A_D(6) = -3.750000D0
      DO 111 IDX_K = 1, 6
         A_IP(IDX_K) = 1
  111 CONTINUE
      A_IP(1) = 4
      A_IP(2) = 1
      A_IP(3) = 2
      A_IP(4) = 3
      A_IP(5) = 4
      A_IP(6) = 1
      DO 112 IDX_K = 1, 3
         A_PR(IDX_K) = 1.0D0
  112 CONTINUE
      A_PR(1) = -3.500000D0
      A_PR(2) = -1.000000D0
      A_PR(3) = -3.000000D0
      DO 113 IDX_K = 1, 3
         A_PI(IDX_K) = 1.0D0
  113 CONTINUE
      A_PI(1) = -3.250000D0
      A_PI(2) = 3.000000D0
      A_PI(3) = 1.750000D0
      DO 114 IDX_K = 1, 3
         A_DR(IDX_K) = 1.0D0
  114 CONTINUE
      A_DR(1) = 1.000000D0
      A_DR(2) = 2.500000D0
      A_DR(3) = -2.500000D0
      DO 115 IDX_K = 1, 3
         A_DI(IDX_K) = 1.0D0
  115 CONTINUE
      A_DI(1) = 2.250000D0
      A_DI(2) = -2.000000D0
      A_DI(3) = -1.000000D0
      DO 116 IDX_K = 1, 3
         A_IPS1(IDX_K) = 1
  116 CONTINUE
      A_IPS1(1) = 4
      A_IPS1(2) = 1
      A_IPS1(3) = 2
      CALL CDETM2(A_P, A_D, A_IP, A_PR, A_PI, A_DR, A_DI, A_IPS1)
      WRITE (6, 900) 2
      WRITE (6, 916) 'PR', 1, A_PR(1)
      WRITE (6, 916) 'PR', 2, A_PR(2)
      WRITE (6, 916) 'PR', 3, A_PR(3)
      WRITE (6, 916) 'PI', 1, A_PI(1)
      WRITE (6, 916) 'PI', 2, A_PI(2)
      WRITE (6, 916) 'PI', 3, A_PI(3)
      WRITE (6, 916) 'DR', 1, A_DR(1)
      WRITE (6, 916) 'DR', 2, A_DR(2)
      WRITE (6, 916) 'DR', 3, A_DR(3)
      WRITE (6, 916) 'DI', 1, A_DI(1)
      WRITE (6, 916) 'DI', 2, A_DI(2)
      WRITE (6, 916) 'DI', 3, A_DI(3)
      WRITE (6, 908) 'IPS1', 1, A_IPS1(1)
      WRITE (6, 908) 'IPS1', 2, A_IPS1(2)
      WRITE (6, 908) 'IPS1', 3, A_IPS1(3)
C     ---- CASE 3 ----
      DO 117 IDX_K = 1, 6
         A_P(IDX_K) = 1.0D0
  117 CONTINUE
      A_P(1) = 3.750000D0
      A_P(2) = -3.250000D0
      A_P(3) = -2.750000D0
      A_P(4) = 2.500000D0
      A_P(5) = -3.250000D0
      A_P(6) = 3.250000D0
      DO 118 IDX_K = 1, 6
         A_D(IDX_K) = 1.0D0
  118 CONTINUE
      A_D(1) = -1.500000D0
      A_D(2) = 2.750000D0
      A_D(3) = -0.750000D0
      A_D(4) = -2.000000D0
      A_D(5) = 2.750000D0
      A_D(6) = -3.000000D0
      DO 119 IDX_K = 1, 6
         A_IP(IDX_K) = 1
  119 CONTINUE
      A_IP(1) = 3
      A_IP(2) = 4
      A_IP(3) = 1
      A_IP(4) = 2
      A_IP(5) = 3
      A_IP(6) = 4
      DO 120 IDX_K = 1, 3
         A_PR(IDX_K) = 1.0D0
  120 CONTINUE
      A_PR(1) = 3.000000D0
      A_PR(2) = 3.500000D0
      A_PR(3) = 2.500000D0
      DO 121 IDX_K = 1, 3
         A_PI(IDX_K) = 1.0D0
  121 CONTINUE
      A_PI(1) = -3.750000D0
      A_PI(2) = -1.750000D0
      A_PI(3) = 1.750000D0
      DO 122 IDX_K = 1, 3
         A_DR(IDX_K) = 1.0D0
  122 CONTINUE
      A_DR(1) = -1.000000D0
      A_DR(2) = 1.250000D0
      A_DR(3) = -3.500000D0
      DO 123 IDX_K = 1, 3
         A_DI(IDX_K) = 1.0D0
  123 CONTINUE
      A_DI(1) = -3.500000D0
      A_DI(2) = -1.250000D0
      A_DI(3) = -0.750000D0
      DO 124 IDX_K = 1, 3
         A_IPS1(IDX_K) = 1
  124 CONTINUE
      A_IPS1(1) = 3
      A_IPS1(2) = 4
      A_IPS1(3) = 1
      CALL CDETM2(A_P, A_D, A_IP, A_PR, A_PI, A_DR, A_DI, A_IPS1)
      WRITE (6, 900) 3
      WRITE (6, 916) 'PR', 1, A_PR(1)
      WRITE (6, 916) 'PR', 2, A_PR(2)
      WRITE (6, 916) 'PR', 3, A_PR(3)
      WRITE (6, 916) 'PI', 1, A_PI(1)
      WRITE (6, 916) 'PI', 2, A_PI(2)
      WRITE (6, 916) 'PI', 3, A_PI(3)
      WRITE (6, 916) 'DR', 1, A_DR(1)
      WRITE (6, 916) 'DR', 2, A_DR(2)
      WRITE (6, 916) 'DR', 3, A_DR(3)
      WRITE (6, 916) 'DI', 1, A_DI(1)
      WRITE (6, 916) 'DI', 2, A_DI(2)
      WRITE (6, 916) 'DI', 3, A_DI(3)
      WRITE (6, 908) 'IPS1', 1, A_IPS1(1)
      WRITE (6, 908) 'IPS1', 2, A_IPS1(2)
      WRITE (6, 908) 'IPS1', 3, A_IPS1(3)
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
