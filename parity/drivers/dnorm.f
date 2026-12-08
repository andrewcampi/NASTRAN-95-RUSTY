      PROGRAM DNORDR
C     Auto-generated bit-exact parity driver for DNORM (Rusty Etch).
      DOUBLE PRECISION A_X(3)
      DOUBLE PRECISION A_MAG
      INTEGER IDX_K
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 3
         A_X(IDX_K) = 0.0D0
  101 CONTINUE
      A_X(1) = 2.000000D0
      A_X(2) = 0.250000D0
      A_X(3) = 3.250000D0
      A_MAG = -1.500000D0
      CALL DNORM(A_X, A_MAG)
      WRITE (6, 900) 1
      WRITE (6, 916) 'X', 1, A_X(1)
      WRITE (6, 916) 'X', 2, A_X(2)
      WRITE (6, 916) 'X', 3, A_X(3)
      WRITE (6, 916) 'MAG', 1, A_MAG
C     ---- CASE 2 ----
      DO 102 IDX_K = 1, 3
         A_X(IDX_K) = 0.0D0
  102 CONTINUE
      A_X(1) = 0.000000D0
      A_X(2) = 0.000000D0
      A_X(3) = 0.000000D0
      A_MAG = 0.000000D0
      CALL DNORM(A_X, A_MAG)
      WRITE (6, 900) 2
      WRITE (6, 916) 'X', 1, A_X(1)
      WRITE (6, 916) 'X', 2, A_X(2)
      WRITE (6, 916) 'X', 3, A_X(3)
      WRITE (6, 916) 'MAG', 1, A_MAG
C     ---- CASE 3 ----
      DO 103 IDX_K = 1, 3
         A_X(IDX_K) = 0.0D0
  103 CONTINUE
      A_X(1) = -2.750000D0
      A_X(2) = 2.000000D0
      A_X(3) = 3.000000D0
      A_MAG = -2.250000D0
      CALL DNORM(A_X, A_MAG)
      WRITE (6, 900) 3
      WRITE (6, 916) 'X', 1, A_X(1)
      WRITE (6, 916) 'X', 2, A_X(2)
      WRITE (6, 916) 'X', 3, A_X(3)
      WRITE (6, 916) 'MAG', 1, A_MAG
      STOP
  900 FORMAT ('CASE ', I2)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
