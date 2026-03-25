import Data.List (maximumBy)
import Data.Ord (comparing)

parseChild :: String -> (String, Int)
parseChild = (\ws -> (unwords (init ws), read (last ws))) . words

extraEggs :: [(String, Int)] -> Int
extraEggs = (-)
          <$> ((*) <$> length <*> (snd . maximumBy (comparing snd)))
          <*> (sum . map snd)

main :: IO ()
main = interact
     $ show
     . extraEggs
     . map parseChild
     . lines
