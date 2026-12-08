      PROGRAM MAKMDR
C     Auto-generated bit-exact parity driver for MAKMCB (Rusty Etch).
      INTEGER A_MCB(7)
      INTEGER A_IFILE
      INTEGER A_IROW
      INTEGER A_IF
      INTEGER A_IT
      INTEGER IDX_K
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 7
         A_MCB(IDX_K) = 0
  101 CONTINUE
      A_MCB(1) = -3
      A_MCB(2) = -7
      A_MCB(3) = 3
      A_MCB(4) = 2
      A_MCB(5) = 6
      A_MCB(6) = 5
      A_MCB(7) = 3
      A_IFILE = 5
      A_IROW = 1
      A_IF = 1
      A_IT = 5
      CALL MAKMCB(A_MCB, A_IFILE, A_IROW, A_IF, A_IT)
      WRITE (6, 900) 1
      WRITE (6, 908) 'MCB', 1, A_MCB(1)
      WRITE (6, 908) 'MCB', 2, A_MCB(2)
      WRITE (6, 908) 'MCB', 3, A_MCB(3)
      WRITE (6, 908) 'MCB', 4, A_MCB(4)
      WRITE (6, 908) 'MCB', 5, A_MCB(5)
      WRITE (6, 908) 'MCB', 6, A_MCB(6)
      WRITE (6, 908) 'MCB', 7, A_MCB(7)
C     ---- CASE 2 ----
      DO 102 IDX_K = 1, 7
         A_MCB(IDX_K) = 0
  102 CONTINUE
      A_MCB(1) = -7
      A_MCB(2) = 6
      A_MCB(3) = 2
      A_MCB(4) = 0
      A_MCB(5) = -4
      A_MCB(6) = 1
      A_MCB(7) = 6
      A_IFILE = 0
      A_IROW = 2
      A_IF = 0
      A_IT = 0
      CALL MAKMCB(A_MCB, A_IFILE, A_IROW, A_IF, A_IT)
      WRITE (6, 900) 2
      WRITE (6, 908) 'MCB', 1, A_MCB(1)
      WRITE (6, 908) 'MCB', 2, A_MCB(2)
      WRITE (6, 908) 'MCB', 3, A_MCB(3)
      WRITE (6, 908) 'MCB', 4, A_MCB(4)
      WRITE (6, 908) 'MCB', 5, A_MCB(5)
      WRITE (6, 908) 'MCB', 6, A_MCB(6)
      WRITE (6, 908) 'MCB', 7, A_MCB(7)
C     ---- CASE 3 ----
      DO 103 IDX_K = 1, 7
         A_MCB(IDX_K) = 0
  103 CONTINUE
      A_MCB(1) = 13
      A_MCB(2) = -3
      A_MCB(3) = -6
      A_MCB(4) = 4
      A_MCB(5) = -1
      A_MCB(6) = 12
      A_MCB(7) = -8
      A_IFILE = -2
      A_IROW = 2
      A_IF = -3
      A_IT = -1
      CALL MAKMCB(A_MCB, A_IFILE, A_IROW, A_IF, A_IT)
      WRITE (6, 900) 3
      WRITE (6, 908) 'MCB', 1, A_MCB(1)
      WRITE (6, 908) 'MCB', 2, A_MCB(2)
      WRITE (6, 908) 'MCB', 3, A_MCB(3)
      WRITE (6, 908) 'MCB', 4, A_MCB(4)
      WRITE (6, 908) 'MCB', 5, A_MCB(5)
      WRITE (6, 908) 'MCB', 6, A_MCB(6)
      WRITE (6, 908) 'MCB', 7, A_MCB(7)
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
